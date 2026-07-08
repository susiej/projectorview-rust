#![allow(unused_imports)]
use eframe::{egui, App, Frame};
use egui::{Scene, Ui, Pos2};
use std::time::{Duration, Instant};

use crate::*;

type LayoutT = Vec<Vec<Option<usize>>>;


#[derive(Debug, Clone)]
pub enum CanvasType {
    Preview,
    Projection,
}


#[derive(Debug)]
pub struct Canvas {
    canvas_type: CanvasType,
    pdf_layout: Arc<Mutex<PdfLayout>>,
    pdf: Option<Arc<Mutex<Pdf>>>,
    scale_factor: f32,
    min_line_width: u32,
    invert: bool,
    imgs: Vec<egui::Image<'static>>,
    c_imgs: Vec<egui::ColorImage>,
    mirrored: bool,
    rotation: u32,
    current_layout: LayoutT,
    max_w: f32,
    max_h: f32,
    num_cols: usize,
    num_rows: usize,

}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            canvas_type: CanvasType::Preview,
            pdf_layout: Default::default(),
            pdf: None,
            scale_factor: 1.0,
            min_line_width: 0,
            invert: false,
            imgs: Vec::new(),
            c_imgs: Vec::new(),
            mirrored: false,
            rotation: 0,

            current_layout: vec![],
            max_w: 0.0,
            max_h: 0.0,
            num_cols: 0,
            num_rows: 0,
        }
    }
}

impl Canvas {
    pub fn new(canvas_type: CanvasType, pdf_layout: Arc<Mutex<PdfLayout>>) -> Self {
        Self {
            canvas_type,
            pdf_layout,
            ..Default::default()
        }
    }

    pub fn set_pdf(&mut self, pdf: Option<Arc<Mutex<Pdf>>>) {
        self.pdf = pdf;
        self.recreate();
    }

    pub fn recreate(&mut self) {
        if let Some(p) = &self.pdf {
            //self.imgs = p.create_images(Some(1.0), Some(1.0));
            self.c_imgs = p.lock().unwrap().create_images(Some(2.0), Some(1.0));
        }
        self.create_layout();
    }

    pub fn calc_scene_rect(&mut self) -> Rect {
        self.create_layout();
        let w = self.num_cols as f32 * self.max_w;
        let h = self.num_rows as f32 * self.max_h;

        //return Rect{min: Pos2{x: 0.0, y: 0.0}, max: Pos2{x: self.max_w, y: self.max_h}}
        return Rect{min: Pos2{x: 0.0, y: 0.0}, max: Pos2{x: w, y: h}}
    }

    pub fn draw(&mut self, ui: &mut Ui, scene_rect: &mut egui::Rect, textures: &Vec<egui::TextureHandle>) {

        let scene = match self.canvas_type {
            CanvasType::Preview => Scene::new()
                .zoom_range(egui::Rangef::new(0.0, 1000.0)),
            //    .max_inner_size(egui::Vec2::new(w, h)),
            CanvasType::Projection => Scene::new()
                .zoom_range(egui::Rangef::point(self.scale_factor)),
         //       .max_inner_size(egui::Vec2::new(w, h)),
        };

        self.create_layout();
        scene.show(ui, scene_rect, |ui| {
            if self.pdf.is_some() {
                self.layout_images(ui, false, textures);
            }
        });
    }

    pub fn set_invert(&mut self, invert: bool) {
        self.invert = invert;
    }

    pub fn set_mirrored(&mut self, mirrored: bool) {
        self.mirrored = mirrored;
    }

    pub fn set_rotation(&mut self, rotation: u32) {
        self.rotation = rotation;
        //reset transform
        //rotate
    }

    pub fn set_min_line_width(&mut self, min_line_width: u32) {
        self.min_line_width = min_line_width;
    }


    fn create_column_layout(&self, start_page: usize, end_page: usize, columns: usize ) -> LayoutT {
        let start = start_page - 1;
        let end = end_page - 1;
        let mut layout: LayoutT = vec![vec![]];
        let mut j = 0;
        for p in start..=end {
            if layout[j].len() == columns {
                layout.push(vec![]);
                j += 1;
            }
            layout[j].push(Some(p));
        }
        return layout;
    }

    fn create_row_layout(&self, start_page: usize, end_page: usize, rows: usize) -> LayoutT {
        let start = start_page - 1;
        let end = end_page - 1;
        let mut layout: LayoutT = vec![];
        for _r in 0..rows {
            layout.push(vec![]);
        }
        let mut r = 0;
        for p in start..=end {
            if r == rows {
                r = 0;
            }
            layout[r].push(Some(p));
            r += 1;
        }
        return layout;
    }

    fn create_layout(&mut self) {
        //if self.imgs.len() == 0 {
        if self.c_imgs.len() == 0 {
            self.num_cols = 0;
            self.num_rows = 0;
            return
        }

        let pdf_layout = self.pdf_layout.lock().unwrap();
        // TODO allow drag?
        let current_layout = match pdf_layout.layout_type {
            LayoutType::Columns => self.create_column_layout(
                pdf_layout.get_start_page(), 
                pdf_layout.get_end_page(),
                pdf_layout.get_columns(),
            ),
            LayoutType::Rows => self.create_row_layout(
                pdf_layout.get_start_page(), 
                pdf_layout.get_end_page(),
                pdf_layout.get_rows(),
            ),
            LayoutType::Custom => pdf_layout.get_custom_layout(),
        };

        let mut max_w: f32 = 0.0;
        let mut max_h: f32 = 0.0;
        let num_rows = current_layout.len();
        let num_cols = if num_rows > 0 { 
            current_layout[0].len()
        }
        else {
            0
        };
        let mut cropboxes: Vec<mupdf::Rect> = vec![];
        if let Some(p) = &self.pdf {
            cropboxes = p.lock().unwrap().get_cropboxes().clone();
        }

        for (_r, col) in current_layout.iter().enumerate() {
            for (_c, v) in col.iter().enumerate() {
                if let Some(v) = v {
                    //let cbox = &self.pdf.get_cropboxes()[*v];
                    let cbox = cropboxes[*v as usize];
                    max_w = max_w.max(cbox.x1 - cbox.x0);
                    max_h = max_h.max(cbox.y1 - cbox.y0);
                }
            }
        }
        self.current_layout = current_layout;
        self.max_w = max_w;
        self.max_h = max_h;
        self.num_cols = num_cols;
        self.num_rows = num_rows;
    }

    pub fn get_textures(&self, ctx: &egui::Context) -> Vec<egui::TextureHandle> {
        let mut textures: Vec<egui::TextureHandle> = Vec::new();
        for (i, img) in self.c_imgs.iter().enumerate() {
            let id = match self.canvas_type {
                CanvasType::Preview => format!("preview_page_{i}"),
                CanvasType::Projection => format!("projection_page_{i}"),
            };
            let texture: egui::TextureHandle = ctx.load_texture(id, self.c_imgs[i].clone(), Default::default());
            textures.push(texture);
        }
        return textures;
    }

    fn layout_images(&self, ui: &mut Ui, resize: bool, textures: &Vec<egui::TextureHandle>) {
        if self.c_imgs.len() == 0 {
            // TODO set no drag?
            return
        }
        for (r, col) in self.current_layout.iter().enumerate() {
            for (c, v) in col.iter().enumerate() {
                if let Some(v) = v {
                    //let img = &self.imgs[*v];
                    // TODO invert?
                    let x = c as f32 * self.max_w;
                    let y = r as f32 * self.max_h;
                    let min = Pos2{ x: x, y: y};
                    let max = Pos2{ x: x + self.max_w, y: y + self.max_h };
                    //let texture: egui::TextureHandle = ui.ctx().load_texture("page_{c}_{r}", self.c_imgs[*v].clone(), Default::default());
                    let texture = textures[*v].clone();
                    let size = texture.size_vec2();
                    let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                    egui::Image::new(sized_texture).paint_at(&ui, egui::Rect{ min: min, max: max});


                }
            }
        }
        if resize {
            println!("TODO resize");
        }
    }
}
