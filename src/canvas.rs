#![allow(unused_imports)]
use eframe::{egui, App, Frame};
use egui::{Scene, Ui, Pos2};

use crate::*;

type LayoutT = Vec<Vec<Option<usize>>>;

#[derive(Debug, Clone)]
pub enum LayoutType {
    Columns,
    Rows,
    Custom,
}

#[derive(Debug, Clone)]
pub enum CanvasType {
    Preview,
    Projection,
}


#[derive(Debug)]
pub struct Canvas {
    canvas_type: CanvasType,
    pdf: Option<Arc<Pdf>>,
    scale_factor: f32,
    min_line_width: u32,
    invert: bool,
    imgs: Vec<egui::Image<'static>>,
    c_imgs: Vec<egui::ColorImage>,
    columns: usize,
    rows: usize,
    start_page: usize,
    end_page: Option<usize>,
    mirrored: bool,
    rotation: u32,
    layout_type: LayoutType,
    custom_layout: LayoutT,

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
            pdf: None,
            scale_factor: 1.0,
            min_line_width: 0,
            invert: false,
            imgs: Vec::new(),
            c_imgs: Vec::new(),
            columns: 1,
            rows: 1,
            start_page: 1,
            end_page: None,
            mirrored: false,
            rotation: 0,
            layout_type: LayoutType::Columns,
            custom_layout: vec![],

            current_layout: vec![],
            max_w: 0.0,
            max_h: 0.0,
            num_cols: 0,
            num_rows: 0,
        }
    }
}

impl Canvas {
    pub fn new(canvas_type: CanvasType) -> Self {
        Self {
            canvas_type,
            ..Default::default()
        }
    }

    pub fn set_pdf(&mut self, pdf: Option<Arc<Pdf>>) {
        self.pdf = pdf;
        self.recalculate();
    }

    fn recalculate(&mut self) {
        if let Some(p) = &self.pdf {
            //self.imgs = p.create_images(Some(1.0), Some(1.0));
            self.c_imgs = p.create_images(Some(1.0), Some(1.0));
        }
        self.create_layout();
    }

    pub fn calc_scene_rect(&self) -> Rect {
        let w = self.num_cols as f32 * self.max_w;
        let h = self.num_rows as f32 * self.max_h;

        //return Rect{min: Pos2{x: 0.0, y: 0.0}, max: Pos2{x: self.max_w, y: self.max_h}}
        return Rect{min: Pos2{x: 0.0, y: 0.0}, max: Pos2{x: w, y: h}}
    }

    pub fn draw(&mut self, ui: &mut Ui, scene_rect: &mut egui::Rect) {

        let scene = match self.canvas_type {
            CanvasType::Preview => Scene::new()
                .zoom_range(egui::Rangef::new(0.0, 1000.0)),
            //    .max_inner_size(egui::Vec2::new(w, h)),
            CanvasType::Projection => Scene::new()
                .zoom_range(egui::Rangef::point(self.scale_factor)),
         //       .max_inner_size(egui::Vec2::new(w, h)),
        };
        scene.show(ui, scene_rect, |ui| {
            if self.pdf.is_some() {
                self.layout_images(ui, false);
            }
        });
    }

    pub fn set_layout_type(&mut self, layout_type: LayoutType) {
        self.layout_type = layout_type;
    }

    pub fn set_start_page(&mut self, start_page: usize) {
        self.start_page = start_page;
    }

    pub fn set_end_page(&mut self, end_page: usize) {
        self.end_page = Some(end_page);
    }

    pub fn set_rows(&mut self, rows: usize) {
        self.rows = rows;
    }

    pub fn set_columns(&mut self, columns: usize) {
        self.columns = columns;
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

    pub fn redraw(&self, resize: bool) {
        // TODO create images
        // TODO layout images(resize)
    }

    fn get_end_page(&self) -> usize {
        if let Some(e) = self.end_page { 
            e
        } else {
            if let Some(p) = &self.pdf {
                p.page_count()
            }
            else {
                1
            }
        }
    }

    fn create_column_layout(&self) -> LayoutT {

        let start = self.start_page - 1;
        let end = self.get_end_page() - 1;
        let mut layout: LayoutT = vec![vec![]];
        let mut j = 0;
        for p in start..=end {
            if layout[j].len() == self.columns {
                layout.push(vec![]);
                j += 1;
            }
            layout[j].push(Some(p));
        }
        return layout;
    }

    fn create_row_layout(&self) -> LayoutT {
        let start = self.start_page - 1;
        let end = self.get_end_page() - 1;
        let mut layout: LayoutT = vec![];
        for r in 0..self.rows {
            layout.push(vec![]);
        }
        let mut r = 0;
        for p in start..=end {
            if r == self.rows {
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
        // TODO allow drag?
        let current_layout = match self.layout_type {
            LayoutType::Columns => self.create_column_layout(),
            LayoutType::Rows => self.create_row_layout(),
            LayoutType::Custom => self.custom_layout.clone(),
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
            cropboxes = p.get_cropboxes().clone();
        }

        for (r, col) in current_layout.iter().enumerate() {
            for (c, v) in col.iter().enumerate() {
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

    fn layout_images(&self, ui: &mut Ui, resize: bool) {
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
                    //println!("| {:?} {:?} {:?}", v, min, max);
                    //println!("{:?}", img);
                    //self.imgs[*v].paint_at(&ui, egui::Rect{ min: min, max: max});
                    let texture: egui::TextureHandle = ui.ctx().load_texture("page_{c}_{r}", self.c_imgs[*v].clone(), Default::default());
                    let size = texture.size_vec2();
                    let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                    egui::Image::new(sized_texture).paint_at(&ui, egui::Rect{ min: min, max: max});


                }
            }
        }
    }
}
