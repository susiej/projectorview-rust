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
    path: String,
    trim_unit: TrimUnit,
    display_lists: Vec<DisplayList>,
    cropboxes: Vec<mupdf::Rect>,
    pub needs_update: bool,
}


impl Pdf {
    pub fn new(path: String, trim_unit: TrimUnit, trims: Trims) -> Self {
        let (doc, path, cropboxes, display_lists) = Self::_set_pdf(path, trim_unit, trims);
        Self {
            doc,
            trims,
            path,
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
            //println!("needs update");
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
        //page.set_crop_box(ab);
        //return page;

        //let cb = self.cropboxes[i];
        let cb = page.media_box().unwrap(); // start with media box
        //println!("---");
        //println!("{:?} mediabox", cb);
        //let ab = page.art_box().unwrap();
        //println!("{:?} artbox", ab);
        //let ab = page.trim_box().unwrap();
        //println!("{:?} trimbox", ab);
        //let ab = page.bleed_box().unwrap();
        //println!("{:?} bleedbox", ab);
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

    //pub fn create_images(&self, scale_factor: Option<f32>, min_line_width: Option<f32>) -> Vec<egui::Image<'static>> {
    pub fn create_images(&self, scale_factor: Option<f32>, min_line_width: Option<f32>) -> Vec<egui::ColorImage> {

        //let start = Instant::now();

        let mut ctx = Context::default();
        if let Some(w) = min_line_width {
            ctx.set_graphics_min_line_width(w);
        }
        let mut matrix: Matrix = Matrix::IDENTITY;
        if let Some(s) = scale_factor {
            matrix.scale(s, s);
        }
        let c_imgs: Vec<egui::ColorImage> = (&self.display_lists).into_par_iter()
            .map(|display_list| {
                //let start_inner = Instant::now();
                //let _ = pdf_page.set_rotation(0);
                let pixmap = display_list.to_pixmap(&matrix, &Colorspace::device_rgb(), false).unwrap();
                //let start_inner = Instant::now();
                let width = pixmap.width();
                let height = pixmap.height();
                let samples = pixmap.samples();
                //let duration_inner = start_inner.elapsed();
                let img = egui::ColorImage::from_rgb([width as usize, height as usize], samples);
                //let duration_inner = start_inner.elapsed();
                //println!("c{:?}", duration_inner);
                return img
            }).collect();
        //let duration = start.elapsed();
        //println!("Time elapsed in expensive_function() is: {:?}", duration);
        return c_imgs;
        //return imgs;
    }

    pub fn set_pdf(&mut self, path: String) {
        let (doc, path, cropboxes, display_lists) = Self::_set_pdf(path, self.trim_unit, self.trims);
        self.doc = doc;
        self.path = path;
        self.display_lists = display_lists;
        self.cropboxes = cropboxes;
    }

    pub fn _set_pdf(path: String, trim_unit: TrimUnit, trims: Trims) -> (PdfDocument, String, Vec<mupdf::Rect>, Vec<DisplayList>) {
        let doc = PdfDocument::open(&path).unwrap();
        //let ctm = Matrix::default();
        let mut cropboxes = Vec::new();
        let mut display_lists = Vec::new();
        //let intent = doc.output_intent();
        //println!("intent {:?}", intent);
        for i in 0..doc.page_count().unwrap() {
        //for i in 0..1 {
            let page = doc.load_page(i).unwrap();
           // page.wrap_content();
            let pdf_page: PdfPage = page.clone().try_into().unwrap();
            let pdf_page = Pdf::calc_box(pdf_page, trim_unit, trims);
            //let op = pdf_page.clone().uses_overprint();
            //println!("overprint {:?}", op);
            //let sep = pdf_page.clone().separations();
            //println!("sep {:?}", sep);
            cropboxes.push(pdf_page.crop_box().unwrap());
            display_lists.push(page.clone().to_display_list(true).unwrap());
        }
        //let svg = page.to_svg(&ctm).unwrap();
       // let src = egui::ImageSource::from(( "bytes://pdf.svg", svg.clone().into_bytes()));
       // let img = egui::Image::new(src.clone());
        (doc, path, cropboxes, display_lists)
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

    pub fn set_trim_left(&mut self, t: f32) {
        self.trims.left = t;
    }

    pub fn set_trim_right(&mut self, t: f32) {
        self.trims.right = t;
    }

    pub fn set_trim_top(&mut self, t: f32) {
        self.trims.top = t;
    }

    pub fn set_trim_bottom(&mut self, t: f32) {
        self.trims.bottom = t;
    }

    pub fn right_label(ui: &mut Ui, label: &str) {
		ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
			ui.label(label);
		});
    }

    pub fn ui_pdf_trims(ui: &mut Ui, pdf: &mut Pdf) {
        let before_trim_unit = pdf.trim_unit;
        let before_trims = pdf.trims;
        ui.group(|ui| {
            egui::Grid::new("trim_grid")
                .num_columns(2)
                .spacing([20.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Trims");
                    ui.end_row();
                    ui.label("");
                    egui::ComboBox::from_id_salt("pdf_trims")
                        .selected_text(format!("{:?}", pdf.trim_unit))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Pixels, "pixels");
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Cms, "cms");
                            ui.selectable_value(&mut pdf.trim_unit, TrimUnit::Inches, "inches");
                        });
                    ui.end_row();

                    Pdf::right_label(ui, "Left");
                    ui.add(egui::DragValue::new(&mut pdf.trims.left).speed(1.0));
                    ui.end_row();

                    Pdf::right_label(ui, "Right");
                    ui.add(egui::DragValue::new(&mut pdf.trims.right).speed(1.0));
                    ui.end_row();

                    Pdf::right_label(ui, "Top");
                    ui.add(egui::DragValue::new(&mut pdf.trims.top).speed(1.0));
                    ui.end_row();

                    Pdf::right_label(ui, "Bottom");
                    ui.add(egui::DragValue::new(&mut pdf.trims.bottom).speed(1.0));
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
        ui.group(|ui| {
           egui::Grid::new("layer_grid")
               .num_columns(2)
               .spacing([20.0, 4.0])
               .striped(true)
               .show(ui, |ui| {
                   ui.label("Layers");
                   ui.end_row();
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
