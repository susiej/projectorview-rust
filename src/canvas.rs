#![allow(unused_imports)]
use eframe::{egui, App, Frame};
use egui::{Scene, Ui, Pos2, Vec2};
use std::time::{Duration, Instant};
use rayon::prelude::*;

use crate::*;
use display_info::DisplayInfo;
use eframe::emath::Rot2;

type LayoutT = Vec<Vec<Option<usize>>>;



#[derive(Debug, Clone, Copy)]
pub enum CanvasType {
    Preview,
    Projection,
}

#[derive(Debug, PartialEq, Clone, Copy)]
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

    // rotate on the spot
    fn rot_rect(&self, rect: &egui::Rect) -> egui::Rect {
        return rect.rotate_bb(Rot2::from_angle(self.angle()));
    }
    fn rot_vec(&self, v: Vec2) -> Vec2 {
        match self {
            Self::R0 => v,
            Self::R90 => Vec2{x: -v.y, y: v.x},
            Self::R180 => Vec2{x: -v.x, y: -v.y},
            Self::R270 => Vec2{x: v.y, y: -v.x},
        }
    }

    fn rot_pos(&self, pos: &Pos2) -> Pos2 {
        let v = self.rot_vec(pos.to_vec2());
        return v.to_pos2()
    }
    fn backwards(&self) -> Rotation {
        match self {
            Self::R0 | Self::R180 => *self,
            Self::R90 => Self::R270,
            Self::R270 => Self::R90,
        }
    }
    pub fn diff(self, other: Rotation) -> Rotation {
        let s = self as u32;
        let o = other as u32;
        let d = 360 + s - o;
        let d = d % 360;
        match d {
            0 => Rotation::R0,
            90 => Rotation::R90,
            180 => Rotation::R180,
            270 => Rotation::R270,
            _ => unreachable!(),
        }

    }
}


#[derive(Debug)]
pub struct Canvas {
    canvas_type: CanvasType,
    pdf_layout: Arc<Mutex<PdfLayout>>,
    pdf: Option<Arc<Mutex<Pdf>>>,
    scale_factor: f32,
    min_line_width: f32,
    invert: bool,
    c_imgs: Vec<egui::ColorImage>,
    mirrored: bool,
    rotation: Rotation,
    current_layout: LayoutT,
    max_w: f32,
    max_h: f32,
    num_cols: usize,
    num_rows: usize,
    pub connected_scene_rect: Option<egui::Rect>,
    connected_scene_rotation: Rotation,
    connected_canvas_scale_factor: f32,
    show_projection_handle: bool,
    display_info: Option<DisplayInfo>, 
    config: Settings,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            canvas_type: CanvasType::Preview,
            pdf_layout: Default::default(),
            pdf: None,
            scale_factor: 1.0,
            min_line_width: 1.0,
            invert: false,
            c_imgs: Vec::new(),
            mirrored: false,
            rotation: Rotation::R0,

            current_layout: vec![],
            max_w: 0.0,
            max_h: 0.0,
            num_cols: 0,
            num_rows: 0,
            connected_scene_rect: None,
            connected_scene_rotation: Rotation::R0,
            connected_canvas_scale_factor: 1.0,
            show_projection_handle: true,
            display_info: None,
            config: Settings::default(),
        }
    }
}

impl Canvas {
    pub fn new(canvas_type: CanvasType, pdf_layout: Arc<Mutex<PdfLayout>>, config: Settings) -> Self {
        Self {
            canvas_type,
            pdf_layout,
            config,
            ..Default::default()
        }
    }

    pub fn is_inverted(&self) -> bool {
        return self.invert;
    }

    pub fn set_display_info(&mut self, display_info: Option<DisplayInfo>) {
        self.display_info = display_info;
        self.scale_factor = self.calc_scale_factor();
    }

    pub fn connect_scene_rect(&mut self, rect: Option<egui::Rect>, rotation: Rotation, scale_factor: f32) {
        self.connected_scene_rect = rect;
        self.connected_scene_rotation = rotation;
        self.connected_canvas_scale_factor = scale_factor;
    }

    pub fn set_pdf(
        &mut self, 
        pdf: Option<Arc<Mutex<Pdf>>>, 
    ) {
        self.pdf = pdf;
        self.scale_factor = self.calc_scale_factor();
        self.recreate();
    }

    pub fn recreate(&mut self) {
        if let Some(p) = &self.pdf {
            /*
            let mut line_width = self.min_line_width; 
            println!("--");
            println!("{line_width}");
            line_width = line_width.max(self.scale_factor);
            println!("{line_width}");
            if self.display_info.is_some() {
                let sf = self.calc_real_scale_factor();
                line_width = line_width / sf;
                line_width = line_width.max(self.scale_factor);
            }
            println!("{line_width}");
            */
            self.c_imgs = p.lock().unwrap().create_images(self.scale_factor, self.invert, self.min_line_width);
        }
        self.create_layout();
    }


    pub fn calc_scene_rect(&mut self) -> Rect {
        self.create_layout();
        let w = self.num_cols as f32 * self.max_w;
        let h = self.num_rows as f32 * self.max_h;
        let min = Pos2{x: 0.0, y: 0.0};
        let max = Pos2{x: w, y: h};
        let rect = Rect{min: min, max: max};
        let rect = self.rotation.rot_rect(&rect);
        /*
        let rect = match self.rotation {
            Rotation::R0 => rect,
            Rotation::R90 => rect.translate(egui::Vec2{x: self.max_h, y: 0.0}),
            Rotation::R180 => rect.translate(egui::Vec2{x: 0.0, y: 0.0 - self.max_h}),
            Rotation::R270 => rect.translate(egui::Vec2{x: self.max_h , y: 0.0 - self.max_w}),
        };
        */

		return rect;
    }

    pub fn to_rotated_pos(&self, pos: egui::Pos2, rotation: Rotation) -> egui::Pos2 {
        let newpos = match rotation {
            Rotation::R0 => pos,
            Rotation::R90 => egui::Pos2{x: pos.y, y: 0.0 - pos.x},
            Rotation::R180 => egui::Pos2{x: 0.0 - pos.x, y: 0.0 - pos.y},
            Rotation::R270 => egui::Pos2{x: 0.0 - pos.y, y: pos.x},
        };
        return newpos;
    }

    pub fn from_rotated_pos(&self, pos: egui::Pos2, rotation: Rotation) -> egui::Pos2 {
        self.to_rotated_pos(pos, rotation.backwards())
    }

    pub fn get_scale_factor(&self) -> f32 {
        return self.scale_factor;
    }

    pub fn calc_scale_factor(&self) -> f32 {
        match self.canvas_type {
            CanvasType::Projection => self.calc_real_scale_factor(),
            CanvasType::Preview => {
                let sf = 2.0;
                if self.pdf.is_some() {
                    return sf;
                }
                else {
                    return 1.0;
                }
            }
        }
    }

    pub fn calc_overlap(&self, direction: Direction) -> f32 {
        let overlaps = self.pdf_layout.lock().unwrap().get_overlaps();
        let amount = match direction {
            Direction::Vertical => overlaps.vertical,
            Direction::Horizontal => overlaps.horizontal,
        };
        let amount = amount * self.scale_factor;
        let pdfdpi = 72.0;
        let pdfdpm = pdfdpi * 1000.0 / 25.4;
        match overlaps.unit {
            MeasureUnit::Cms => amount * pdfdpm / 100.0,
            MeasureUnit::Inches => amount * pdfdpm / 100.0 * 25.4,
        }
    }

    pub fn calc_real_scale_factor(&self) -> f32{
        if !self.display_info.is_some() {
            return 0.001;
        }
        let di = self.display_info.clone().unwrap();
        let pdfdpi = 72.0;
        let pdfdpm = pdfdpi * 1000.0 / 25.4;
        let projection_width = match self.config.calibration.unit {
            CalibrationUnit::Mms => self.config.calibration.width_mm as f32 / 1000.0,
            CalibrationUnit::Inches => self.config.calibration.width_in_n as f32 + (self.config.calibration.width_in_p as f32 / 8.0) * 25.4 / 1000.0,
        };
        let devicedpm = di.width as f32 / projection_width;
        let sf = devicedpm / pdfdpm; // / self.scale_factor;
        return sf;
    }

    pub fn draw(&mut self, ui: &mut Ui, scene_rect: &mut egui::Rect, textures: &Vec<PageTextures>) {
        //println!("{:#?}", ui.visuals());
       // DisplayInfo { id: 4, name: "Display 4", friendly_name: "Apple TV (AirPlay)", raw_handle: 4, x: 1728, y: 397, width: 1280, height: 720, width_mm: 451, height_mm: 253, rotation: 0.0, scale_factor: 1.0, frequency: 60.0, is_primary: false, is_builtin: false }

        let scene = match self.canvas_type {
            CanvasType::Preview => Scene::new()
                .zoom_range(egui::Rangef::new(0.01, 1000.0)),
            CanvasType::Projection => {
                //let sf = self.calc_real_scale_factor();

                Scene::new()
                    //.zoom_range(egui::Rangef::point(sf))
                    .zoom_range(egui::Rangef::point(1.0))
                },
        };
        let s = scene_rect.size();
        let a = ui.available_size();
        let scale = (s / a).max_elem();

        self.create_layout();
        scene.show(ui, scene_rect, |ui| {
            if self.pdf.is_some() {
                self.layout_images(ui, textures);

                if let Some(connected_rect) = self.connected_scene_rect && self.show_projection_handle {
                    // the handle needs to be propotional to the width of the scene or it will get
                    // too big/small
                    //let radius = w / 150.0; 
                    let radius = 10.0 * scale;
                    let pos = connected_rect.center();
                    let pos = self.to_rotated_pos(pos, self.connected_scene_rotation);
                    let pos = pos / (self.connected_canvas_scale_factor / self.scale_factor);
                    let painted_rect = self.connected_scene_rotation.clone();

                    let painted_rect = painted_rect.rot_rect(&connected_rect);
                    let mut painted_rect = painted_rect / (self.connected_canvas_scale_factor / self.scale_factor);
                    painted_rect.set_center(pos);

                    let painter = ui.painter();
                    painter.rect_stroke(
                        painted_rect, 
                        egui::CornerRadius::same(0 as u8),
                        egui::Stroke{width: (4.0_f32).max(radius / 10.0), color: egui::Color32::DARK_RED},
                        egui::StrokeKind::Outside,
                    );
                    
                    let button_rect = Rect::from_center_size(pos, Vec2::splat(radius * 2.0));
                    let response = ui.place(button_rect,
                            egui::Button::new(" ")
                            .fill(egui::Color32::TRANSPARENT)
                            .corner_radius(egui::CornerRadius::same(radius as u8))
                            .stroke(egui::Stroke{width: (4.0_f32).max(radius / 5.0), color: egui::Color32::DARK_RED})
                            .sense(egui::Sense::drag())
                    );
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
                    }
                    if response.total_drag_delta().is_some() {
                        let newpos = painted_rect.center() + response.drag_delta();
                        let newpos = self.from_rotated_pos(newpos, self.connected_scene_rotation);
                        let newpos = newpos * (self.connected_canvas_scale_factor / self.scale_factor);
                        let mut new_connected_rect = connected_rect.clone();
                        new_connected_rect.set_center(newpos);
                        self.connected_scene_rect = Some(new_connected_rect);
                    }
                }
            }
        });
    }

    #[allow(unused)]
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

    fn create_row_layout(&self, start_page: usize, end_page: usize, columns: usize) -> LayoutT {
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
        for _ in (filled_cols + 1)..columns {
            layout[j].push(None);
        }

        return layout;
    }

    fn create_column_layout(&self, start_page: usize, end_page: usize, rows: usize ) -> LayoutT {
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

        for row in layout.iter() {
            for (j, col) in row.iter().enumerate() {
                new_layout[j].push(col.clone());
            }
        }
        *layout = new_layout;
    }
    fn reverse_rows(&self, layout: &mut LayoutT) {
        for row in layout.iter_mut() {
            row.reverse();
        }
    }

    fn reverse_cols(&self, layout: &mut LayoutT) {
        layout.reverse();
    }

    #[allow(unused)]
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

    pub fn get_rotation(&self) -> Rotation {
        return self.rotation.clone();
    }

    fn create_layout(&mut self) {
        //println!("create layout");
        //if self.imgs.len() == 0 {
        if self.c_imgs.len() == 0 {
            self.num_cols = 0;
            self.num_rows = 0;
            return
        }

        let pdf_layout = self.pdf_layout.lock().unwrap();
        let current_layout = match pdf_layout.layout_type {
            LayoutType::Rows => self.create_row_layout(
                pdf_layout.get_start_page(), 
                pdf_layout.get_end_page(),
                pdf_layout.get_columns(),
            ),
            LayoutType::Columns => self.create_column_layout(
                pdf_layout.get_start_page(), 
                pdf_layout.get_end_page(),
                pdf_layout.get_rows(),
            ),
            LayoutType::Custom => pdf_layout.get_custom_layout(),
        };

        //self.rotate_layout(&mut current_layout);

        let mut max_w: f32 = 0.0;
        let mut max_h: f32 = 0.0;
        let num_rows = current_layout.len();
        let num_cols = if num_rows > 0 { 
            current_layout[0].len()
        }
        else {
            0
        };

        for (_r, col) in current_layout.iter().enumerate() {
            for (_c, v) in col.iter().enumerate() {
                if let Some(v) = v {
                    let ci = self.c_imgs[*v as usize].clone();
                    max_w = max_w.max(ci.width() as f32);
                    max_h = max_h.max(ci.height() as f32);
                }
            }
        }
        self.current_layout = current_layout;
        self.max_w = max_w;
        self.max_h = max_h;
        self.num_cols = num_cols;
        self.num_rows = num_rows;
    }

    pub fn get_textures(&self, ctx: &egui::Context) -> Vec<PageTextures> {
        let canvas_type = self.canvas_type;
        let textures: Vec<PageTextures> = (&self.c_imgs).into_par_iter()
            .enumerate()
            .map(|(i, img)| {
                let id = match canvas_type {
                    CanvasType::Preview => format!("preview_page_{i}"),
                    CanvasType::Projection => format!("projection_page_{i}"),
                };
                return PageTextures::new(ctx, img.clone(), &id);
            }).collect();
        return textures;
    }

    fn layout_images(&self, ui: &mut Ui, textures: &Vec<PageTextures>) {
        if textures.len() == 0 || self.current_layout.len() == 0 {
            return
        }
        let mut max_heights = vec![0.0f32; self.current_layout.len()];
        let mut max_widths = vec![0.0f32; self.current_layout[0].len()];
        for (r, col) in self.current_layout.iter().enumerate() {
            for (c, v) in col.iter().enumerate() {
                if let Some(v) = v {
                    let page_textures = textures[*v].clone();
                    max_widths[c] = max_widths[c].max(page_textures.width);
                    max_heights[r] = max_heights[r].max(page_textures.height);
                }
            }
        }
        for (r, col) in self.current_layout.iter().enumerate() {
            for (c, v) in col.iter().enumerate() {
                if let Some(v) = v {
                    let x: f32 = max_widths[0..c].iter().sum();
                    let h_overlap = self.calc_overlap(Direction::Horizontal) * (c as f32);
                    let x = x - h_overlap;
                    let y: f32 = max_heights[0..r].iter().sum();
                    let v_overlap = self.calc_overlap(Direction::Vertical) * (r as f32);
                    let y = y - v_overlap;
                    let pic_origin = Pos2{x: x, y: y};
                    let pic_origin = self.rotation.rot_pos(&pic_origin);
                    let angle = self.rotation.angle();

                    let page_textures = textures[*v].clone();
                    for pos_texture in page_textures.pos_textures {
                        let texture = pos_texture.texture;
                        let size = texture.size_vec2();
                        let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                        let pos = pos_texture.pos;
                        let pos = self.rotation.rot_pos(&pos);
                        let max_pos = Pos2{x: pos.x + pos_texture.width, y: pos.y + pos_texture.height};

                        let min_pos = pos + pic_origin.to_vec2();
                        let max_pos = max_pos + pic_origin.to_vec2();
                        let rect = egui::Rect{ min: min_pos, max: max_pos};
                        let mut img = egui::Image::new(sized_texture)
                            .rotate(angle, Vec2::splat(0.0));

                        if self.mirrored {
                            img = img.clone().uv(egui::Rect::from_min_max(
                                egui::pos2(0.0, 1.0),
                                egui::pos2(1.0, 0.0),
                            ));
                        }
                        img.paint_at(&ui, rect);
                    }


                }
            }
        }
    }

    pub fn ui_rotation(ui: &mut Ui, canvas: &mut Canvas) -> (Rotation, Rotation) {
        ui.label("Rotation");
        let before_rotation = canvas.rotation;
        egui::ComboBox::from_id_salt("canvas_rotation")
            .selected_text(format!("{:?}", canvas.rotation.clone() as i32))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut canvas.rotation, Rotation::R0, "0");
                ui.selectable_value(&mut canvas.rotation, Rotation::R90, "90");
                ui.selectable_value(&mut canvas.rotation, Rotation::R180, "180");
                ui.selectable_value(&mut canvas.rotation, Rotation::R270, "270");
            });
        (before_rotation, canvas.rotation)
    }

    pub fn ui_show_projection_handle(ui: &mut Ui, canvas: &mut Canvas) {
        ui.add(egui::Checkbox::new(&mut canvas.show_projection_handle, "Show projection handle"));
    }

    pub fn ui_invert(ui: &mut Ui, canvas: &mut Canvas) {
        let before_invert = canvas.invert;
        ui.add(egui::Checkbox::new(&mut canvas.invert, "Invert"));
        if before_invert != canvas.invert {
            if let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
        }
    }
    pub fn ui_mirrored(ui: &mut Ui, canvas: &mut Canvas) {
        //TODO: speed up by only refreshing layout rather than all images
        let before_mirrored = canvas.mirrored;
        ui.add(egui::Checkbox::new(&mut canvas.mirrored, "Mirrored"));
        if before_mirrored != canvas.mirrored {
            if let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
        }
    }

    pub fn ui_min_line_width(ui: &mut Ui, canvas: &mut Canvas) {
        let before_mlw = canvas.min_line_width;
        ui.label("Min Line Width");
        ui.add(egui::DragValue::new(&mut canvas.min_line_width).speed(1.0).range(1..=30));
        if before_mlw != canvas.min_line_width {
            if let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
        }
    }
}
