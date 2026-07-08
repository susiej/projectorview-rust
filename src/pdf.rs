#![allow(unused_imports)]
use eframe::{egui, App, Frame};
use std::path::{Path, PathBuf};

use mupdf::context::Context;
use mupdf::document::Document;
use mupdf::pdf::document::PdfDocument;
use mupdf::pdf::page::PdfPage;
use mupdf::page::Page;
use mupdf::pixmap::Pixmap;
use mupdf::colorspace::Colorspace;
use mupdf::matrix::Matrix;
use mupdf::Rect;
use egui::Vec2;

#[derive(Debug, Clone)]
pub enum TrimUnit {
    Pixels,
    Cms,
    Inches,
}

#[derive(Default, Debug, Clone)]
struct Trims {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

#[derive(Debug)]
pub struct Pdf {
    doc: PdfDocument,
    trims: Trims,
    path: String,
    trim_unit: TrimUnit,
    cropboxes: Vec<Rect>
}

impl Pdf {
    pub fn new(path: String) -> Self {
        let (doc, path, cropboxes) = Self::_set_pdf(path);
        Self {
            doc,
            trims: Default::default(),
            path,
            trim_unit: TrimUnit::Pixels,
            cropboxes,
        }
    }

    pub fn calc_box(&self, mut page: PdfPage, i: usize) {
        let convert = |v| {
            match self.trim_unit {
                TrimUnit::Pixels => v,
                TrimUnit::Cms => v * 72.0 / 2.53,
                TrimUnit::Inches => v * 72.0,
            }
        };

        let cb = self.cropboxes[i];
        let x0 = cb.x0 + convert(self.trims.left);
        let y0 = cb.y0 + convert(self.trims.top);
        let x1 = cb.x1 - convert(self.trims.right);
        let y1 = cb.y1 - convert(self.trims.bottom);
        let r = Rect::new(x0, y0, x1, y1);
        if cb == r { // cb.contains(r) ?
            let _ = page.set_crop_box(r);
        }
    }

    pub fn get_cropboxes(&self) -> &Vec<Rect> {
        return &self.cropboxes;
    }

    //pub fn create_images(&self, scale_factor: Option<f32>, min_line_width: Option<f32>) -> Vec<egui::Image<'static>> {
    pub fn create_images(&self, scale_factor: Option<f32>, min_line_width: Option<f32>) -> Vec<egui::ColorImage> {
        //let layers = self.doc.layer_ui_configs();
        let mut imgs: Vec<egui::Image> = Vec::new();
        let mut c_imgs: Vec<egui::ColorImage> = Vec::new();

        let mut ctx = Context::default();
        if let Some(w) = min_line_width {
            ctx.set_graphics_min_line_width(w);
        }
        //let mode: String = "RGB".to_string();
        let mut matrix: Matrix = Matrix::IDENTITY;
        if let Some(s) = scale_factor {
            matrix.scale(s, s);
        }
        for i in 0..self.doc.page_count().unwrap() {
            let page = self.doc.load_page(i).unwrap();
            let mut pdf_page: PdfPage = page.try_into().unwrap();
            let _ = pdf_page.set_rotation(0);
            let mut pixmap = pdf_page.to_pixmap(&matrix, &Colorspace::device_rgb(), true, true).unwrap();
            //pixmap.set_resolution(300, 300);
            //let src = egui::ImageSource::from(( format!("bytes://pdf_{i}.ppm"), pixmap.samples().to_vec()));
            //let img = egui::Image::new(src.clone());
            //let svg = pdf_page.to_svg(&matrix).unwrap();
            //let b = svg.clone().into_bytes();
            //let src = egui::ImageSource::from(( format!("bytes://pdf_{i}.svg"), svg.clone().into_bytes()));
            //let img = egui::Image::new(src.clone());
            //println!("{:?}", img);
            //imgs.push(img);
            let width = pixmap.width();
            let height = pixmap.height();
            let samples = pixmap.samples();
            let pixels: Vec<egui::Color32> = samples
                .chunks(4)
                .map(|chunk| egui::Color32::from_rgba_unmultiplied(chunk[0], chunk[1], chunk[2], chunk[3]))
                .collect();
            let c_img = egui::ColorImage {
                size: [width as usize, height as usize],
                source_size: Vec2{x: width as f32, y: height as f32},
                pixels,
            };
            
            c_imgs.push(c_img);
            
        }
        return c_imgs;
        //return imgs;
    }

    pub fn set_pdf(&mut self, path: String) {
        let (doc, path, cropboxes) = Self::_set_pdf(path);
        self.doc = doc;
        self.path = path;
        self.cropboxes = cropboxes;
    }

    pub fn _set_pdf(path: String) -> (PdfDocument, String, Vec<Rect>) {
        let doc = PdfDocument::open(&path).unwrap();
        //let ctm = Matrix::default();
        let mut cropboxes = Vec::new();
        for i in 0..doc.page_count().unwrap() {
            let page = doc.load_page(i).unwrap();
            let pdf_page: PdfPage = page.try_into().unwrap();
            cropboxes.push(pdf_page.crop_box().unwrap());
        }
        //let svg = page.to_svg(&ctm).unwrap();
       // let src = egui::ImageSource::from(( "bytes://pdf.svg", svg.clone().into_bytes()));
       // let img = egui::Image::new(src.clone());
        (doc, path, cropboxes)
    }

    pub fn page_count(&self) -> usize {
        self.doc.page_count().unwrap() as usize
    }

    pub fn set_trim_units(&mut self, u: TrimUnit) {
        self.trim_unit = u;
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


}
