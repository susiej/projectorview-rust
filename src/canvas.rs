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



#[derive(Debug)]
pub struct Canvas {
    canvas_type: CanvasType,
    pdf_layout: Arc<Mutex<PdfLayout>>,
    transformations: Transformations,
    pdf: Option<Arc<Mutex<Pdf>>>,
    scale_factor: f32,
    min_line_width: f32,
    invert: bool,
    c_imgs: Vec<egui::ColorImage>,
    current_layout: LayoutT,
    max_w: f32,
    max_h: f32,
    num_cols: usize,
    num_rows: usize,
    pub connected_scene_rect: Option<egui::Rect>,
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
            transformations: Default::default(),
            pdf: None,
            scale_factor: 1.0,
            min_line_width: 1.0,
            invert: false,
            c_imgs: Vec::new(),

            current_layout: vec![],
            max_w: 0.0,
            max_h: 0.0,
            num_cols: 0,
            num_rows: 0,
            connected_scene_rect: None,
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
        self.invert
    }

    pub fn set_display_info(&mut self, display_info: Option<DisplayInfo>) {
        self.display_info = display_info;
        self.scale_factor = self.calc_scale_factor();
    }

    pub fn set_transformations(&mut self, transformations: Transformations) {
        self.transformations = transformations;
    }

    pub fn connect_scene_rect(&mut self, rect: Option<egui::Rect>, scale_factor: f32) {
        self.connected_scene_rect = rect;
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


    pub fn calc_scene_rect(&mut self, rect: &mut Rect) {
        self.create_layout();
        let w = self.num_cols as f32 * self.max_w;
        let h = self.num_rows as f32 * self.max_h;
        rect.min = Pos2{x: 0.0, y: 0.0};
        rect.max = Pos2{x: w, y: h};
        //let rect = Rect{min, max};
        //let rect = self.transformations.rotation.rot_rect(&rect);
        /*
        let rect = match self.rotation {
            Rotation::R0 => rect,
            Rotation::R90 => rect.translate(egui::Vec2{x: self.max_h, y: 0.0}),
            Rotation::R180 => rect.translate(egui::Vec2{x: 0.0, y: 0.0 - self.max_h}),
            Rotation::R270 => rect.translate(egui::Vec2{x: self.max_h , y: 0.0 - self.max_w}),
        };
        */

		//rect
    }

    /*
    pub fn to_rotated_pos(&self, pos: egui::Pos2, rotation: Rotation) -> egui::Pos2 {
        match rotation {
            Rotation::R0 => pos,
            Rotation::R90 => egui::Pos2{x: pos.y, y: 0.0 - pos.x},
            Rotation::R180 => egui::Pos2{x: 0.0 - pos.x, y: 0.0 - pos.y},
            Rotation::R270 => egui::Pos2{x: 0.0 - pos.y, y: pos.x},
        }
    }
    */

    //pub fn from_rotated_pos(&self, pos: egui::Pos2, rotation: Rotation) -> egui::Pos2 {
    //    self.to_rotated_pos(pos, rotation.backwards())
    //}

    pub fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }

    pub fn calc_scale_factor(&self) -> f32 {
        match self.canvas_type {
            CanvasType::Projection => self.calc_real_scale_factor(),
            CanvasType::Preview => {
                let sf = 2.0;
                if self.pdf.is_some() {
                    sf
                }
                else {
                    1.0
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
        sf
    }

    pub fn draw(&mut self, ui: &mut Ui, scene_rect: &mut egui::Rect, textures: &[PageTextures]) {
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
                    let pos = pos / (self.connected_canvas_scale_factor / self.scale_factor);
                    let mut painted_rect = connected_rect / (self.connected_canvas_scale_factor / self.scale_factor);
                    painted_rect.set_center(pos);

                    let painter = ui.painter();
                    painter.rect_stroke(
                        painted_rect, 
                        egui::CornerRadius::same(0),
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
                        let drag_delta = response.drag_delta();
                        let newpos = painted_rect.center() + drag_delta;
                        let newpos = newpos * (self.connected_canvas_scale_factor / self.scale_factor);

                        let mut new_connected_rect = connected_rect;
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

        layout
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
        layout
    }

    fn transpose_layout(&self, layout: &mut LayoutT) {
        if layout.is_empty() {
            return;
        }
        let mut new_layout : LayoutT = vec![Vec::new(); layout[0].len()];

        for row in layout.iter() {
            for (j, col) in row.iter().enumerate() {
                new_layout[j].push(*col);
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
        match self.transformations.rotation {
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
        //println!("create layout");
        //if self.imgs.len() == 0 {
        if self.c_imgs.is_empty() {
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

        for col in current_layout.iter() {
            for v in col.iter().flatten() {
                let ci = self.c_imgs[*v].clone();
                max_w = max_w.max(ci.width() as f32);
                max_h = max_h.max(ci.height() as f32);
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
                PageTextures::new(ctx, img.clone(), &id)
            }).collect();
        textures
    }

    fn layout_images(&self, ui: &mut Ui, textures: &[PageTextures]) {
        if textures.is_empty() || self.current_layout.is_empty() {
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
                    let mut pic_origin = Pos2{x, y};
                    pic_origin = self.transformations.rotation.rot_pos(&pic_origin);

                    let page_textures = textures[*v].clone();
                    for pos_texture in page_textures.pos_textures {
                        let mut angle = self.transformations.rotation.angle();
                        let texture = pos_texture.texture;
                        let size = texture.size_vec2();
                        let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                        let mut pos = pos_texture.pos;
                        pos = self.transformations.rotation.rot_pos(&pos);
                        let max_pos = Pos2{x: pos.x + pos_texture.width, y: pos.y + pos_texture.height};

                        let min_pos = pos + pic_origin.to_vec2();
                        let max_pos = max_pos + pic_origin.to_vec2();
                        let mut rect = egui::Rect{ min: min_pos, max: max_pos};
                        if self.transformations.mirror_x {
                            rect.min.x = -rect.min.x;
                            rect.max.x = -rect.max.x;
                            if self.transformations.rotation == Rotation::R90 || self.transformations.rotation == Rotation::R270 {
                                angle = -angle;
                            }
                        }
                        if self.transformations.mirror_y {
                            rect.min.y = -rect.min.y;
                            rect.max.y = -rect.max.y;
                            if self.transformations.rotation == Rotation::R90 || self.transformations.rotation == Rotation::R270 {
                                angle = -angle;
                            }
                        }

                        let img = egui::Image::new(sized_texture)
                            .rotate(angle, Vec2::splat(0.0));


                        img.paint_at(ui, rect);
                    }


                }
            }
        }
    }

    /*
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
    */

    pub fn ui_show_projection_handle(ui: &mut Ui, canvas: &mut Canvas) {
        ui.add(egui::Checkbox::new(&mut canvas.show_projection_handle, "Show projection handle"));
    }

    pub fn ui_invert(ui: &mut Ui, canvas: &mut Canvas) {
        let before_invert = canvas.invert;
        ui.add(egui::Checkbox::new(&mut canvas.invert, "Invert Colours"));
        if before_invert != canvas.invert
            && let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
    }
    /*
    pub fn ui_mirrored(ui: &mut Ui, canvas: &mut Canvas, oldpos: Pos2) -> Pos2 {
        //TODO: speed up by only refreshing layout rather than all images
        let before_mirror_x = canvas.mirror_x;
        let before_mirror_y = canvas.mirror_y;
        ui.add(egui::Checkbox::new(&mut canvas.mirror_x, "Mirror X"));
        ui.add(egui::Checkbox::new(&mut canvas.mirror_y, "Mirror Y"));
        let mut pos = oldpos;
        if before_mirror_x != canvas.mirror_x {
            if before_mirror_x != canvas.mirror_x {
                pos.x = pos.x * -1.0;
            }
        } 
        if before_mirror_y != canvas.mirror_y {
            if before_mirror_y != canvas.mirror_y {
                pos.y = pos.y * -1.0;
            }
        }
        if before_mirror_x != canvas.mirror_x || before_mirror_y != canvas.mirror_y {
            if let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
        }
        return pos;
    }
    */

    pub fn ui_min_line_width(ui: &mut Ui, canvas: &mut Canvas) {
        let before_mlw = canvas.min_line_width;
        ui.label("Min Line Width");
        ui.add(egui::DragValue::new(&mut canvas.min_line_width).speed(1.0).range(1..=30));
        if before_mlw != canvas.min_line_width 
            && let Some(pdf) = &canvas.pdf {
                pdf.lock().unwrap().projected_needs_update = true;
            }
    }
}
