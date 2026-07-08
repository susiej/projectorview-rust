#![allow(unused_imports)]
use eframe::{egui, App, Frame};
use std::path::{Path, PathBuf};
use egui::{Ui, Grid, Modal, Id};

use mupdf::context::Context;
use mupdf::document::Document;
use mupdf::pdf::document::PdfDocument;
use mupdf::pdf::page::PdfPage;
use mupdf::DisplayList;
use mupdf::page::Page;
use mupdf::pixmap::Pixmap;
use mupdf::colorspace::Colorspace;
use mupdf::matrix::Matrix;
use egui::Vec2;
use serde::{Serialize, Deserialize};
use std::time::{Duration, Instant};
use rayon::prelude::*;
use mupdf::pdf::document::PdfLayerConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub enum TrimUnit {
    Pixels,
    Cms,
    Inches,
}

impl TrimUnit {
    pub fn to_string(&self) -> &'static str{
        match self {
            Self::Pixels => "px",
            Self::Cms => "cm",
            Self::Inches => "inch",
        }
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub struct Trims {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Debug)]
pub struct Pdf {
    doc: PdfDocument,
    trims: Trims,
    trim_unit: TrimUnit,
    display_lists: Vec<DisplayList>,
    cropboxes: Vec<mupdf::Rect>,
    pub needs_update: bool,
}


impl Pdf {
    pub fn new(path: String, trim_unit: TrimUnit, trims: Trims) -> Self {
        let (doc, cropboxes, display_lists) = Self::_set_pdf(path, trim_unit, trims);
        Self {
            doc,
            trims,
            trim_unit,
            display_lists,
            cropboxes,
            needs_update: false,
        }
    }

    pub fn get_doc(&self) -> &PdfDocument {
        return &self.doc;
    }

    pub fn get_needs_update(&self) -> bool {
        return self.needs_update;
    }

    pub fn set_needs_update(&mut self, needs_update: bool) {
        self.needs_update = needs_update;
        if needs_update {
            self.redraw();
        }
    }

    pub fn calc_box(mut page: PdfPage, trim_unit: TrimUnit, trims: Trims) -> PdfPage {
        let convert = |v| {
            match trim_unit {
                TrimUnit::Pixels => v,
                TrimUnit::Cms => v * 72.0 / 2.53,
                TrimUnit::Inches => v * 72.0,
            }
        };
        let cb = page.media_box().unwrap(); // start with media box
        let x0 = cb.x0 + convert(trims.left);
        let y0 = cb.y0 + convert(trims.top);
        let x1 = cb.x1 - convert(trims.right);
        let y1 = cb.y1 - convert(trims.bottom);
        let r = mupdf::Rect::new(x0, y0, x1, y1);
        //println!("{:?} approx rect", r);
        if cb.contains(r.x0, r.y0) && cb.contains(r.x1, r.y1) { 
            let _ = page.set_crop_box(r);
        }
        return page;
    }

    pub fn get_cropboxes(&self) -> &Vec<mupdf::Rect> {
        return &self.cropboxes;
    }

    pub fn get_trims(&self) -> Trims {
        return self.trims.clone();
    }
    pub fn set_trims(&mut self, trims: Trims) {
        self.trims = trims;
    }
    pub fn get_trim_unit(&self) -> TrimUnit {
        return self.trim_unit.clone();
    }
    pub fn set_trim_unit(&mut self, trim_unit: TrimUnit) {
        self.trim_unit = trim_unit;
    }

    pub fn create_images(&self, scale_factor: Option<f32>, invert: bool, min_line_width: f32) -> (Vec<egui::ColorImage>, f32) {
        let mut sf = scale_factor.unwrap_or_else(|| 1.0);

        if sf > 1.0 && self.display_lists.len() > 0 {
            let size = self.display_lists[0].bounds();
            if (size.width() * sf) > 16384.0 || (size.height() * sf) > 16384.0 {
                sf = 1.0;
            }
        }

        let mut matrix: Matrix = Matrix::IDENTITY;
        matrix.scale(sf, sf);
        let c_imgs: Vec<egui::ColorImage> = (&self.display_lists).into_par_iter()
            .map(|display_list| {
                let mut ctx = Context::get();
                ctx.set_graphics_min_line_width(min_line_width);
                if min_line_width.fract() != 0.0 {
                    ctx.set_aa_level(0);
                }
                let mut pixmap = display_list.to_pixmap(&matrix, &Colorspace::device_rgb(), false).unwrap();
                if invert {
                    let _ = pixmap.invert();
                }
                let width = pixmap.width();
                let height = pixmap.height();
                let samples = pixmap.samples();
                let img = egui::ColorImage::from_rgb([width as usize, height as usize], samples);
                return img
            }).collect();
        return (c_imgs, sf);
    }

    /*
    pub fn set_pdf(&mut self, path: String) {
        let (doc, path, cropboxes, display_lists) = Self::_set_pdf(path, self.trim_unit, self.trims);
        self.doc = doc;
        self.path = path;
        self.display_lists = display_lists;
        self.cropboxes = cropboxes;
    }
    */

    pub fn _set_pdf(path: String, trim_unit: TrimUnit, trims: Trims) -> (PdfDocument, Vec<mupdf::Rect>, Vec<DisplayList>) {
        let doc = PdfDocument::open(&path).unwrap();
        let mut cropboxes = Vec::new();
        let mut display_lists = Vec::new();
        for i in 0..doc.page_count().unwrap() {
            let page = doc.load_page(i).unwrap();
            let pdf_page: PdfPage = page.clone().try_into().unwrap();
            let pdf_page = Pdf::calc_box(pdf_page, trim_unit, trims);
            cropboxes.push(pdf_page.crop_box().unwrap());
            display_lists.push(page.clone().to_display_list(true).unwrap());
        }
        (doc, cropboxes, display_lists)
    }

    pub fn redraw(&mut self) {
        let mut cropboxes = Vec::new();
        let mut display_lists = Vec::new();
        for i in 0..self.doc.page_count().unwrap() {
            let page = self.doc.load_page(i).unwrap();
            let pdf_page: PdfPage = page.clone().try_into().unwrap();
            let pdf_page = Pdf::calc_box(pdf_page, self.trim_unit, self.trims);
            cropboxes.push(pdf_page.crop_box().unwrap());
            display_lists.push(page.clone().to_display_list(true).unwrap());
        }
        self.cropboxes = cropboxes;
        self.display_lists = display_lists;
    }

    pub fn page_count(&self) -> usize {
        self.doc.page_count().unwrap() as usize
    }

    pub fn is_large_page(&self) -> bool {
        if self.page_count() == 0 {
            return false;
        }
        let page = self.doc.load_page(0).unwrap();
        let bounds = page.bounds().unwrap();
        if bounds.width() > 5000.0 || bounds.height() > 5000.0 {
            return true;
        }
        return false;

    }

    pub fn right_label(ui: &mut Ui, label: &str) {
		ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
			ui.label(label);
		});
    }

    pub fn ui_pdf_trims(ui: &mut Ui, pdf: &mut Pdf) {
        let before_trim_unit = pdf.trim_unit;
        let before_trims = pdf.trims;
        ui.heading("Trims");
        ui.group(|ui| {
            ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
            let speed = match pdf.trim_unit {
                TrimUnit::Pixels => 1.0,
                TrimUnit::Cms => 0.01,
                TrimUnit::Inches => 0.01,
            };
            egui::Grid::new("trim_grid")
                .num_columns(2)
                .spacing([20.0, 4.0])
                .show(ui, |ui| {
                    ui.end_row();
                    ui.label("");
                    egui::ComboBox::from_id_salt("pdf_trims")
                        .selected_text(pdf.trim_unit.to_string())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Pixels, "px");
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Cms, "cm");
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Inches, "inch");
                        });
                    ui.end_row();

                    Pdf::right_label(ui, "Left");
                    ui.add(egui::DragValue::new(&mut pdf.trims.left).speed(speed));
                    ui.end_row();

                    Pdf::right_label(ui, "Right");
                    ui.add(egui::DragValue::new(&mut pdf.trims.right).speed(speed));
                    ui.end_row();

                    Pdf::right_label(ui, "Top");
                    ui.add(egui::DragValue::new(&mut pdf.trims.top).speed(speed));
                    ui.end_row();

                    Pdf::right_label(ui, "Bottom");
                    ui.add(egui::DragValue::new(&mut pdf.trims.bottom).speed(speed));
                });
        });
        if (before_trim_unit != pdf.trim_unit) || (before_trims != pdf.trims) {
            pdf.set_needs_update(true);
        }
    }

    pub fn ui_pdf_layers(ui: &mut Ui, pdf: &mut Pdf) {
        let doc = pdf.get_doc();
        let mut layers = doc.layer_ui_configs();
        let before_layers = layers.clone();
        ui.heading("Layers");
        ui.group(|ui| {
            ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
            egui::Grid::new("layer_grid")
               .num_columns(2)
               .spacing([20.0, 4.0])
               .show(ui, |ui| {
                    for (i, layer) in layers.clone().into_iter().enumerate() {
                        if !layer.locked {
                            ui.add(egui::Checkbox::new(&mut layers[i].selected, layer.text));
                        }
                        else {
                            ui.add(egui::Label::new(layer.text));
                            ui.add(egui::Label::new("(locked)"));
                        }
                        ui.end_row();
                    }
                });
        });
        if before_layers != layers {
            doc.set_layer_ui_configs(layers);
            pdf.set_needs_update(true);
        }

    }


}
