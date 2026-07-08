#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![allow(unused_imports)]

use eframe::{egui, App, Frame};
use egui_file::FileDialog;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use egui::Rect;
use serde::Deserialize;
use anyhow::{Result, Context as _};

use mupdf::context::Context;
use mupdf::document::Document;
use mupdf::page::Page;
use mupdf::pixmap::Pixmap;
use mupdf::matrix::Matrix;

mod pdf;
use pdf::*;

mod settings;
use settings::*;

mod canvas;
use canvas::*;

mod pdflayout;
use pdflayout::*;

fn main() -> Result<()> {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

	let config: Settings = confy::load("ProjectorView", None)?;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([config.geometry.width, config.geometry.height]),
        ..Default::default()
    };
    eframe::run_native(
        "ProjectorView",
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(ProjectorView::new(config)))
        }),
    )
	.unwrap();
	Ok(())
}

struct ProjectorView {
    name: String,
    //scale_factor: f32,
    pdf: Option<Arc<Pdf>>,
    preview_canvas: Canvas,
    preview_scene_rect: Rect,
    projected_canvas: Option<Canvas>,
    projected_scene_rect: Rect,
	last_size: Option<Rect>,
    config: Settings,
    filename: Option<String>,
    pdf_layout: Arc<Mutex<PdfLayout>>,
}

impl ProjectorView {
    fn new(config: Settings) -> Self {
        let pdf_layout: Arc<Mutex<PdfLayout>> = Default::default();
        Self {
            name: "ProjectorView".to_owned(),
            //scale_factor: 2.0,
            pdf: None,
            preview_canvas: Canvas::new(CanvasType::Preview, pdf_layout.clone()),
            preview_scene_rect: Rect::ZERO,
            projected_canvas: None,
            projected_scene_rect: Rect::ZERO,
            last_size: None,
            config,
            filename: None,
            pdf_layout,
        }
    }

    fn check_resizing(&mut self, ctx: &egui::Context) {
        let current_size = ctx.input(|i| i.viewport().inner_rect.unwrap());
        if let Some(last) = self.last_size {
			let mut changed = false;
            if last != current_size {
                // Window is currently resizing
                self.last_size = Some(current_size);
            } else {
                if current_size.size().y != self.config.geometry.height {
                    self.config.geometry.height = current_size.size().y;
                    changed = true;
                }
                if current_size.size().x != self.config.geometry.width {
                    self.config.geometry.width = current_size.size().x;
                    changed = true;
                }
                if changed {
                    let _ = confy::store("ProjectorView", None, &self.config);
                }
            }
        }
        else {
            self.last_size = Some(current_size);
        }
    }
}

impl eframe::App for ProjectorView {

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        self.check_resizing(ctx);
        if self.pdf_layout.lock().unwrap().get_needs_update() {
            self.preview_scene_rect = self.preview_canvas.calc_scene_rect();
            if let Some(proj_canvas) = &mut self.projected_canvas {
                self.projected_scene_rect = proj_canvas.calc_scene_rect();
            }
            self.pdf_layout.lock().unwrap().set_needs_update(false);

            if let Some(filename) = self.filename.clone() {
                let pdf_layout = self.pdf_layout.lock().unwrap();
                let layout_config = LayoutConfig{
                    start_page: pdf_layout.get_start_page(),
                    end_page: pdf_layout.get_end_page(),
                    columns: pdf_layout.get_columns(),
                    rows: pdf_layout.get_rows(),
                    custom_layout: pdf_layout.get_custom_layout(),
                };
                self.config.layouts.insert(filename, layout_config);
                let _ = confy::store("ProjectorView", None, &self.config);
                drop(pdf_layout);
            }
        }

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open").clicked() {
                        if let Some(path_buf) = rfd::FileDialog::new()
                                .add_filter("Text Files", &["pdf"]).pick_file() {
                            println!("Selected file: {:?}", path_buf);
                            if let Some(path) = path_buf.to_str() {
                                self.filename = Some(path.to_string());
                                let pdf = Pdf::new(path.to_string());
                                self.pdf = Some(Arc::new(pdf));
                                let num_pages = self.pdf.as_ref().unwrap().page_count();


                                let _ = &self.pdf_layout.lock().unwrap().set_num_pages(num_pages);
                                let _ = &self.pdf_layout.lock().unwrap().set_pdf(self.pdf.clone());
                                self.preview_canvas.set_pdf(self.pdf.clone());
                                if let Some(layout_config) = self.config.layouts.get(path) {
                                    let mut pdf_layout = self.pdf_layout.lock().unwrap();
                                    pdf_layout.set_start_page(layout_config.start_page);
                                    pdf_layout.set_end_page(layout_config.end_page);
                                    pdf_layout.set_columns(layout_config.columns);
                                    pdf_layout.set_rows(layout_config.rows);
                                    pdf_layout.set_custom_layout(layout_config.custom_layout.clone());
                                    drop(pdf_layout);
                                }
                                self.preview_scene_rect = self.preview_canvas.calc_scene_rect();
                            }
                        }
                    }
                    if ui.button("Quit").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });

        });
        
        egui::SidePanel::left("Left").show(ctx, |ui| {
            
            ui.heading("ProjectorView");
            PdfLayout::ui_pdf_layout(ui, &mut self.pdf_layout.lock().unwrap());

            /*
            ui.horizontal(|ui| {
                let name_label = ui.label("Your name: ");
                ui.text_edit_singleline(&mut self.name)
                    .labelled_by(name_label.id);
            });
            */
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            //let mut preview: Canvas = Canvas::new(CanvasType::Preview);
            //ctx.set_pixels_per_point(1.0);
            self.preview_canvas.draw(ui, &mut self.preview_scene_rect);
            //ui.add(egui::Slider::new(&mut self.age, 0..=120).text("age"));
            //if ui.button("Increment").clicked() {
            //    self.age += 1;
            //}
            //ui.label(format!("Hello '{}', age {}", self.name, self.age));

            //ui.image(egui::include_image!(
            //    "../../../crates/egui/assets/ferris.png"
            //));
        });
    }
}
