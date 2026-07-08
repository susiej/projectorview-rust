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

#[derive(Debug, PartialEq, Clone)]
pub enum Rotation {
    R0 = 0,
    R90 = 90,
    R180 = 180,
    R270 = 270,
}

impl Rotation {
    fn angle(&self) -> f32 {
        let l = match self {
            Self::R0 => 0.0,
            Self::R90 => 90.0,
            Self::R180 => 180.0,
            Self::R270 => 270.0,
        };
        l * std::f32::consts::PI / 180.0
    }

    fn rot_rect(&self, rect: &egui::Rect) -> egui::Rect {

        if matches!(self, Self::R0 | Self::R180) {
            return rect.clone();
        }
        let width = rect.width();
        let height = rect.height();
        
        egui::Rect{min: egui::Pos2{x: rect.min.x, y: rect.min.y}, max: egui::Pos2{ x: rect.min.x + height, y: rect.min.y + width}}
    }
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
    rotation: Rotation,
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
            rotation: Rotation::R0,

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
            self.c_imgs = p.lock().unwrap().create_images(Some(2.0), Some(1.0));
        }
        self.create_layout();
    }

    pub fn calc_scene_rect(&mut self) -> Rect {
        self.create_layout();
        let w = self.num_cols as f32 * self.max_w;
        let h = self.num_rows as f32 * self.max_h;
        let rect = Rect{min: Pos2{x: 0.0, y: 0.0}, max: Pos2{x: w, y: h}};
        self.rotation.rot_rect(&rect)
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

    pub fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
        //reset transform
        //rotate
    }

    pub fn set_min_line_width(&mut self, min_line_width: u32) {
        self.min_line_width = min_line_width;
    }


    fn debug_layout(&self, layout: LayoutT) {
		let mut strs: Vec<String> = Vec::new();
        for line in layout {
            let formatted: Vec<String> = line.iter()
                .map(|x| match x {
                    Some(v) => format!("{:3}", v),
                    None => " _ ".to_string(),
                })
                .collect();
            strs.push(formatted.join(", "));
        }
		println!("{:#?}", strs);
    }

    fn create_column_layout(&self, start_page: usize, end_page: usize, columns: usize ) -> LayoutT {
        let start = start_page - 1;
        let end = end_page - 1;
        let num_pages = end_page - start_page;
        let filled_cols = num_pages % columns;
        let mut layout: LayoutT = vec![vec![]];
        let mut j = 0;
        for p in start..=end {
            if layout[j].len() == columns {
                layout.push(vec![]);
                j += 1;
            }
            layout[j].push(Some(p));
        }
        for empty in (filled_cols + 1)..columns {
            layout[j].push(None);
        }

        return layout;
    }

    fn create_row_layout(&self, start_page: usize, end_page: usize, rows: usize) -> LayoutT {
        let start = start_page - 1;
        let end = end_page - 1;
        if rows == 0 {
            return Vec::new();
        }

        let num_pages = end_page - start_page;
        let filled_rows = num_pages % rows;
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
        for empty in (filled_rows + 1)..rows {
            layout[empty].push(None);
        }
        return layout;
    }

    fn transpose_layout(&self, layout: &mut LayoutT) {
        if layout.len() == 0 {
            return;
        }
        let mut new_layout : LayoutT = vec![Vec::new(); layout[0].len()];

        for (i, row) in layout.iter().enumerate() {
            for (j, col) in row.iter().enumerate() {
                new_layout[j].push(col.clone());
            }
        }
        *layout = new_layout;
    }
    fn reverse_rows(&self, layout: &mut LayoutT) {
        for (i, row) in layout.iter_mut().enumerate() {
            row.reverse();
        }
    }

    fn reverse_cols(&self, layout: &mut LayoutT) {
        layout.reverse();
    }

    fn rotate_layout(&self, layout: &mut LayoutT)  {
        match self.rotation {
            Rotation::R0 => {
                // do nothing
            },
            Rotation::R90 => {
                self.transpose_layout(layout);
                self.reverse_rows(layout);
            },
            Rotation::R180 => {
                self.reverse_rows(layout);
                self.reverse_cols(layout);
            },
            Rotation::R270 => {
                self.reverse_rows(layout);
                self.transpose_layout(layout);
            }
        }

    }

    fn create_layout(&mut self) {
        //if self.imgs.len() == 0 {
        if self.c_imgs.len() == 0 {
            self.num_cols = 0;
            self.num_rows = 0;
            return
        }

        let pdf_layout = self.pdf_layout.lock().unwrap();
        let mut current_layout = match pdf_layout.layout_type {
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

        self.rotate_layout(&mut current_layout);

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
                    max_w = max_w.max(cbox.width());
                    max_h = max_h.max(cbox.height());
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
                    let (x, y) = match self.rotation {
                        Rotation::R0 | Rotation::R180 => {
                            (c as f32 * self.max_w,
                            r as f32 * self.max_h)
                        },
                        Rotation::R90 | Rotation::R270 => {
                            (c as f32 * self.max_h,
                            r as f32 * self.max_w)
                        },
                    };
                    let min = Pos2{ x: x, y: y};
                    let max = Pos2{ x: x + self.max_w, y: y + self.max_h };
                    //let texture: egui::TextureHandle = ui.ctx().load_texture("page_{c}_{r}", self.c_imgs[*v].clone(), Default::default());
                    let texture = textures[*v].clone();
                    let size = texture.size_vec2();
                    let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                    let rect = egui::Rect{ min: min, max: max};
                    let img = egui::Image::new(sized_texture)
                        .rotate(self.rotation.angle(), egui::Vec2::splat(0.5))
                        .paint_at(&ui, rect);


                }
            }
        }
        if resize {
            println!("TODO resize");
        }
    }

    pub fn ui_rotation(ui: &mut Ui, canvas: &mut Canvas) {
        ui.label("Rotation");
        egui::ComboBox::from_id_salt("canvas_rotation")
            .selected_text(format!("{:?}", canvas.rotation.clone() as i32))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut canvas.rotation, Rotation::R0, "0");
                ui.selectable_value(&mut canvas.rotation, Rotation::R90, "90");
                ui.selectable_value(&mut canvas.rotation, Rotation::R180, "180");
                ui.selectable_value(&mut canvas.rotation, Rotation::R270, "270");
            });
        
    }
}
