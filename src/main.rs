#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![allow(unused_imports)]

use eframe::{egui, App, Frame};
use egui_file::FileDialog;
use std::fs::File;
use std::io::Read;
use xxhash_rust::xxh3::xxh3_64; 

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use egui::{Rect, Ui, Grid, Modal, Id};
use serde::Deserialize;
use anyhow::{Result, Context as _};

use mupdf::context::Context;
use mupdf::document::Document;
use mupdf::page::Page;
use mupdf::pixmap::Pixmap;
use mupdf::matrix::Matrix;
use std::time::{Duration, Instant};
use argh::FromArgs;
use display_info::DisplayInfo;

mod pdf;
use pdf::*;

mod settings;
use settings::*;

mod canvas;
use canvas::*;

mod pdflayout;
use pdflayout::*;

mod transformations;
use transformations::*;

mod pagetextures;
use pagetextures::*;

fn main() -> eframe::Result {
	let args: Args = argh::from_env();
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

	let config: Settings = confy::load("ProjectorView", None).unwrap_or_default();
    //println!("{:?}", config);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_min_inner_size([300.0, 220.0])
            .with_inner_size([config.geometry.width, config.geometry.height]),
        ..Default::default()
    };
    eframe::run_native(
        "ProjectorView",
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(ProjectorView::new(cc, config, args)))
        }),
    )
	.unwrap();
	Ok(())
}

#[derive(FromArgs)]
/// ProjectorView
struct Args {
    /// an optional filepath to open
    #[argh(option)]
    filepath: Option<String>,
}

struct ProjectorView {
    //scale_factor: f32,
    pdf: Option<Arc<Mutex<Pdf>>>,

	last_size: Option<Rect>,
    config: Settings,
    pdf_config: Option<PdfSettings>,
    filepath: Option<String>,
    filehash: Option<String>,
    pdf_layout: Arc<Mutex<PdfLayout>>,
    transformations: Arc<Mutex<Transformations>>,
    calibrate_open: bool,
    projection_screen: Option<usize>,

    preview_canvas: Canvas,
    projected_canvas: Canvas,

    preview_scene_rect: Rect,
    projected_scene_rect: Rect,
    layout_scene_rect: Rect,

    preview_textures: Vec<PageTextures>,
    projected_textures: Vec<PageTextures>,
    layout_textures: Vec<egui::TextureHandle>,
}

impl ProjectorView {
    fn new(_cc: &eframe::CreationContext<'_>, config: Settings, args: Args) -> Self {
        let pdf_layout: Arc<Mutex<PdfLayout>> = Default::default();
        let transformations: Arc<Mutex<Transformations>> = Default::default();
        let mut s = Self {
            //scale_factor: 2.0,
            pdf: None,

            preview_canvas: Canvas::new(CanvasType::Preview, pdf_layout.clone(), config.clone()),
            projected_canvas: Canvas::new(CanvasType::Projection, pdf_layout.clone(), config.clone()),

            last_size: None,
            config,
            pdf_config: None,
            filepath: None,
            filehash: None,
            pdf_layout,
            transformations,
            calibrate_open: false,
            projection_screen: None,


            preview_scene_rect: Rect::ZERO,
            projected_scene_rect: Rect::ZERO,
            layout_scene_rect: Rect::ZERO,

            preview_textures: Vec::new(),
            projected_textures: Vec::new(),
            layout_textures: Vec::new(),
        };
        if let Some(filepath) = args.filepath {
            s.load_pdf(&filepath);
        }
        s
    }


    fn load_pdf(&mut self, filepath: &str) {
        self.filepath = Some(filepath.to_string());
        let filehash = hash_file_xxhash(filepath).unwrap().to_string();
        let pdf_config: PdfSettings = confy::load(format!("ProjectorView-{}", filehash).as_str(), None).unwrap();
        self.filehash = Some(filehash);
        self.pdf_config = Some(pdf_config);

        let pdf = Pdf::new(
            filepath.to_string(), 
            self.pdf_config.as_ref().unwrap().trims,
        );
        self.pdf = Some(Arc::new(Mutex::new(pdf)));
        let num_pages = self.pdf.as_ref().unwrap().lock().unwrap().page_count();
        self.load_pdf_config();


        let _ = &self.pdf_layout.lock().unwrap().set_num_pages(num_pages);
        let _ = &self.pdf_layout.lock().unwrap().set_pdf(self.pdf.clone());
        self.preview_canvas.set_pdf(self.pdf.clone());
        //self.preview_scene_rect = self.preview_canvas.calc_scene_rect();
        self.preview_canvas.calc_scene_rect(&mut self.preview_scene_rect);
        self.projected_canvas.set_pdf(self.pdf.clone());
        // clear old textures
        self.preview_textures = Vec::new();
        self.projected_textures = Vec::new();
        self.layout_textures = Vec::new();
        //self.projected_scene_rect = self.projected_canvas.calc_scene_rect();
    }

    fn set_display_info(&mut self) {
        let display_infos = DisplayInfo::all().unwrap();
        if let Some(current_screen) = self.projection_screen {
            // if the screen goes away
            if current_screen >= display_infos.len() {
                self.projection_screen = None;
            }
            self.projected_canvas.set_display_info(Some(display_infos[current_screen].clone()));
        }
        else {
            self.projected_canvas.set_display_info(None);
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

    fn check_updating(&mut self, ctx: &egui::Context) {
        let mut update = false;
        if self.pdf_layout.lock().unwrap().get_needs_update() {
            update = true;
        }
        if self.pdf_layout.lock().unwrap().get_needs_new_rect() {
            update = true;
            //self.preview_scene_rect = self.preview_canvas.calc_scene_rect();
            self.preview_canvas.calc_scene_rect(&mut self.preview_scene_rect);
            //self.projected_scene_rect = self.projected_canvas.calc_scene_rect();
            self.projected_canvas.calc_scene_rect(&mut self.projected_scene_rect);
            self.connect_preview_to_projected();
        }
        self.pdf_layout.lock().unwrap().set_needs_update(false);
        self.pdf_layout.lock().unwrap().set_needs_new_rect(false);
        if let Some(pdf) = &self.pdf {
            if pdf.lock().unwrap().preview_needs_update {
                update = true;
                self.preview_canvas.recreate();
            }
            if pdf.lock().unwrap().projected_needs_update {
                update = true;
                self.projected_canvas.recreate();
            }
            pdf.lock().unwrap().set_all_needs_update(false);
        }


        if update {
            self.preview_textures = self.preview_canvas.get_textures(ctx);
            self.projected_textures = self.projected_canvas.get_textures(ctx);
            self.layout_textures = self.pdf_layout.lock().unwrap().get_textures(ctx);
            if self.filepath.is_some() {
                let _ = confy::store("ProjectorView", None, &self.config);
                self.set_pdf_config();
            }
        }
    }

    fn get_pdf_config_name(&self) -> String {
        if let Some(filehash) = &self.filehash {
            return format!("ProjectorView-{}", filehash);
        }
        "ProjectorView-".to_string()
    }

    fn connect_preview_to_projected(&mut self) {
        self.preview_canvas.connect_scene_rect(
            Some(self.projected_scene_rect), 
            self.projected_canvas.get_scale_factor()
        );
    }

    fn set_pdf_config(&mut self) {
        let pdf_layout = self.pdf_layout.lock().unwrap();
        let config_name = self.get_pdf_config_name();
        if let Some(pdf_config) = &mut self.pdf_config
            && let Some(pdf) = &self.pdf {
                let p = pdf.lock().unwrap();
                let mut layer_configs = Vec::new();
                for layer in &p.get_doc().layer_ui_configs() {
                    layer_configs.push(layer.into());
                }
                pdf_config.update(
                    pdf_layout.get_layout_type(),
                    pdf_layout.get_start_page(),
                    pdf_layout.get_end_page(),
                    pdf_layout.get_columns(),
                    pdf_layout.get_rows(),
                    pdf_layout.get_custom_layout(),
                    p.get_trims(),
                    pdf_layout.get_overlaps(),
                    layer_configs,
                );
                let _ = confy::store(&config_name, None, pdf_config);
                //println!("{:?}", x);
        }
    }

    fn load_pdf_config(&mut self) {
        let config_name = self.get_pdf_config_name();
        let pdf_config: PdfSettings  = confy::load(&config_name, None).unwrap_or_default();
        let mut pdf_layout = self.pdf_layout.lock().unwrap();
        pdf_layout.set_layout_type(pdf_config.layout_type);
        pdf_layout.set_start_page(pdf_config.start_page);
        pdf_layout.set_end_page(pdf_config.end_page);
        pdf_layout.set_columns(pdf_config.columns);
        pdf_layout.set_rows(pdf_config.rows);
        pdf_layout.set_custom_layout(pdf_config.custom_layout.clone());
        pdf_layout.set_overlaps(pdf_config.overlaps);
        if let Some(pdf) = &self.pdf {
            pdf.lock().unwrap().set_trims(pdf_config.trims);
            if !pdf_config.layer_configs.is_empty() {
                let mut layer_configs = pdf.lock().unwrap().get_doc().layer_ui_configs();
                for (i, l) in pdf_config.layer_configs.into_iter().enumerate() {
                    layer_configs[i].selected = l.selected;
                }
                pdf.lock().unwrap().get_doc().set_layer_ui_configs(layer_configs);
                pdf.lock().unwrap().redraw();
            }
        }

    }

    fn ui_calibration_window(&mut self, ui: &mut Ui) {
        let _ = Modal::new(Id::new("Calibrate")).show(ui.ctx(), |ui| {
            //println!("{:#?}", ui.style());
            let before_config = self.config.clone();
            egui::Frame::new()
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.heading("Preferences");
                    ui.add_space(20.0);
                    egui::ComboBox::from_id_salt("pdf_layout_type")
                        .selected_text(format!("{:?}", self.config.calibration.unit))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.config.calibration.unit, CalibrationUnit::Mms, "mms");
                            ui.selectable_value(&mut self.config.calibration.unit, CalibrationUnit::Inches, "inches");

                    });
                    match self.config.calibration.unit {
                        CalibrationUnit::Mms => {
                            ui.add(egui::DragValue::new(&mut self.config.calibration.width_mm).speed(1.0).range(10..=4000));

                        }
                        CalibrationUnit::Inches => {
                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(&mut self.config.calibration.width_in_n).speed(1.0).range(10..=4000));
                                egui::ComboBox::from_id_salt("calibration_width_in_p")
                                    .selected_text(format!("{:?}/8", self.config.calibration.width_in_p))
                                    .show_ui(ui, |ui| {
                                        for i in 1..8 {
                                            ui.selectable_value(&mut self.config.calibration.width_in_p, i, format!("{}/8", i));
                                        }

                                });
                            });
                        }
                    }
                    if before_config != self.config {
                        let _ = confy::store("ProjectorView", None, &self.config);
                    }
                    ui.add_space(20.0);
                    if ui.button("Save").clicked() {
                        self.calibrate_open = false;
                    };
            });
        });
    }

    fn ui_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("File", |ui| {
            if ui.button("Open").clicked()
                && let Some(path_buf) = rfd::FileDialog::new()
                        .add_filter("Text Files", &["pdf"]).pick_file() {
                    println!("Selected file: {:?}", path_buf);
                    if let Some(path) = path_buf.to_str() {
                        self.load_pdf(path);
                    }
            }
            if ui.button("Quit").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn ui_screens(&mut self, ui: &mut Ui) {
        let display_infos = DisplayInfo::all().unwrap();
        //println!("{:#?}", display_infos);
        ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
        ui.label("Projected To");
        let old_screen = self.projection_screen;
        egui::ComboBox::from_id_salt("screen")
            .selected_text(self.projection_screen.map_or_else(|| "None", |i| &display_infos[i].friendly_name)) 
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.projection_screen, None, "None");
                for (i, info) in display_infos.iter().enumerate() {
                    ui.selectable_value(&mut self.projection_screen, Some(i), info.friendly_name.clone());
                }
            });
        if old_screen != self.projection_screen {
            self.set_display_info();
            self.projected_canvas.recreate();
            self.projected_textures = self.projected_canvas.get_textures(ui.ctx());

        }
    }
}

fn hash_file_xxhash(filepath: &str) -> Result<u64, std::io::Error> {
    let mut file = File::open(filepath)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let hash_value = xxh3_64(&buffer); 

    Ok(hash_value)
}

impl eframe::App for ProjectorView {

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {

        let display_infos = DisplayInfo::all().unwrap();
        self.set_display_info();

        self.check_resizing(ui.ctx());
        self.check_updating(ui.ctx());
        //println!("{:?}", self.projected_canvas.get_scale_factor());

        egui::Panel::top("menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                self.ui_menu(ui);
            });

        });

        self.preview_canvas.set_transformations(self.transformations.lock().unwrap().clone());
        self.projected_canvas.set_transformations(self.transformations.lock().unwrap().clone());
        
        if self.layout_textures.is_empty() {
            self.layout_textures = self.pdf_layout.lock().unwrap().get_textures(ui.ctx());
        }
        if self.preview_textures.is_empty() {
            self.preview_textures = self.preview_canvas.get_textures(ui.ctx());
        }
        if self.projected_textures.is_empty() {
            self.projected_textures = self.projected_canvas.get_textures(ui.ctx());
        }
        egui::Panel::left("Left").show(ui, |ui| {
            
            if let Some(pdf) = &self.pdf {
                Pdf::ui_pdf_layers(ui, &mut pdf.lock().unwrap());
                PdfLayout::ui_pdf_layout(ui, &mut self.layout_scene_rect, &mut self.pdf_layout.lock().unwrap(), &self.layout_textures);
                PdfLayout::ui_pdf_layout_overlaps(ui, &mut self.pdf_layout.lock().unwrap());
                Pdf::ui_pdf_trims(ui, &mut pdf.lock().unwrap());
                Transformations::ui_transformations(ui, &mut self.transformations.lock().unwrap(), [&mut self.preview_scene_rect, &mut self.projected_scene_rect]);
                ui.heading("Projection Image");
                ui.group(|ui| {
                    self.ui_screens(ui);

                    /*
                    let oldpos = self.projected_scene_rect.center();
                    let newpos = Canvas::ui_mirrored(ui, &mut self.projected_canvas, oldpos);
                    self.projected_scene_rect.set_center(newpos);


                    let (before, after) = Canvas::ui_rotation(ui, &mut self.projected_canvas);
                    if before != after  {
                        let newpos = self.projected_scene_rect.center();
                        let rot = before.diff(after);
                        let newpos = self.projected_canvas.to_rotated_pos(newpos, rot);
                        self.projected_scene_rect.set_center(newpos);
                    }

                    if oldpos != newpos {
                        if self.projection_screen.is_some() {
                            self.preview_canvas.connect_scene_rect(Some(self.projected_scene_rect), self.projected_canvas.get_scale_factor());
                        }
                    }
                    */

                    Canvas::ui_invert(ui, &mut self.projected_canvas);
                    Canvas::ui_min_line_width(ui, &mut self.projected_canvas);
                    Canvas::ui_show_projection_handle(ui, &mut self.preview_canvas);
                });

                if ui.button("Calibrate").clicked() {
                    self.calibrate_open = true;
                }
                if self.calibrate_open {
                    self.ui_calibration_window(ui);
                }
            }

        });
        ui.scope(|ui| {
            ui.visuals_mut().panel_fill = egui::Color32::WHITE;
            egui::CentralPanel::default().show(ui, |ui| {
                self.preview_canvas.draw(ui, &mut self.preview_scene_rect, &self.preview_textures);
                if let Some(r) = self.preview_canvas.connected_scene_rect {
                    self.projected_scene_rect = r;
                }
                //ctx.set_pixels_per_point(1.0);
            });
        });

        if self.projection_screen.is_some() {
            let display_info = &display_infos[self.projection_screen.unwrap()];

            self.connect_preview_to_projected();
            let v_id = egui::ViewportId::from_hash_of("projection_viewport");
            let v_builder = egui::ViewportBuilder::default() 
                .with_position(egui::Pos2{x: (display_info.x + 50) as f32, y: (display_info.y + 50) as f32})
             //   .with_fullscreen(true)
                .with_title("Projection");
            // this needs to be called later (as in not .with_fullscreen) or it opens in the same
            // monitor
            if self.projection_screen != Some(0) {
                ui.ctx().send_viewport_cmd_to(v_id, egui::ViewportCommand::Fullscreen(true));
            }


            ui.ctx().show_viewport_immediate(
                v_id,
                v_builder,
                    //.with_inner_size([200.0, 100.0]),
                |ui, _class| {
                    egui_extras::install_image_loaders(ui.ctx());
                    ui.scope(|ui| {
                        ui.visuals_mut().panel_fill = if self.projected_canvas.is_inverted() { egui::Color32::BLACK} else { egui::Color32::WHITE };

                        egui::CentralPanel::default().show(ui, |ui| {
                            self.projected_canvas.draw(ui, &mut self.projected_scene_rect, &self.projected_textures);
                            self.connect_preview_to_projected();
                        });
                    });

                    if ui.ctx().input(|i| i.viewport().close_requested()) {
                        self.projection_screen = None;
                    }
                },
            );
        }
        else {
            self.preview_canvas.connect_scene_rect(None, 1.0);
        }
    }

}
