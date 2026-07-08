#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![allow(unused_imports)]

use eframe::{egui, App, Frame};
use egui_file::FileDialog;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mupdf::context::Context;
use mupdf::document::Document;
use mupdf::page::Page;
use mupdf::pixmap::Pixmap;
use mupdf::matrix::Matrix;


fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ProjectorView",
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<ProjectorView>::default())
        }),
    )
}

struct Pdf {
    svg: String,
    src: egui::ImageSource<'static>,
}

struct ProjectorView {
    name: String,
    scale_factor: f32,
    pdf: Option<Pdf>,
}

impl Default for ProjectorView {
    fn default() -> Self {
        Self {
            name: "ProjectorView".to_owned(),
            scale_factor: 2.0,
            pdf: None,
        }
    }
}

impl eframe::App for ProjectorView {

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            
            ui.heading("ProjectorView");
			if ui.button("Open").clicked() {
				if let Some(path_buf) = rfd::FileDialog::new().add_filter("Text Files", &["pdf"]).pick_file() {
					println!("Selected file: {:?}", path_buf);
                    if let Some(path) = path_buf.to_str() {
                        let doc = Document::open(path).unwrap();
                        let page = doc.load_page(0).unwrap();
                        let ctx = Context::default();
                        let ctm = Matrix::default();
                        let svg = page.to_svg(&ctm).unwrap();
                        let src = egui::ImageSource::from(( "bytes://pdf.svg", svg.clone().into_bytes()));
                        let pdf = Pdf {
                            svg,
                            src,
                        };
                        self.pdf = Some(pdf);
                        println!("Successfully converted PDF page to SVG");
                    }
				}
			}




			//println!("{}", svg_content);

			// 6. Save SVG to file
			//let mut file = File::create("output.svg")?;
			//file.write_all(svg_content.as_bytes())?;

            ui.horizontal(|ui| {
                let name_label = ui.label("Your name: ");
                ui.text_edit_singleline(&mut self.name)
                    .labelled_by(name_label.id);
            });
            if let Some(pdf) = &self.pdf {
                ui.add(egui::Image::new(pdf.src.clone()));
            }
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
