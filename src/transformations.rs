use crate::*;
use egui::{Scene, Ui, Pos2, Vec2, Rect, Image};
use eframe::emath::Rot2;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Rotation {
    R0 = 0,
    R90 = 90,
    R180 = 180,
    R270 = 270,
}

impl Rotation {
    pub fn angle(&self) -> f32 {
        let l = match self {
            Self::R0 => 0.0,
            Self::R90 => 90.0,
            Self::R180 => 180.0,
            Self::R270 => 270.0,
        };
        l * std::f32::consts::PI / 180.0
    }

    // rotate on the spot
    /*
    pub fn rot_rect(&self, rect: &egui::Rect) -> egui::Rect {
        rect.rotate_bb(Rot2::from_angle(self.angle()))
    }
    */

    pub fn rot_vec(&self, v: Vec2) -> Vec2 {
        match self {
            Self::R0 => v,
            Self::R90 => Vec2{x: -v.y, y: v.x},
            Self::R180 => Vec2{x: -v.x, y: -v.y},
            Self::R270 => Vec2{x: v.y, y: -v.x},
        }
    }

    pub fn rot_pos(&self, pos: &Pos2) -> Pos2 {
        let v = self.rot_vec(pos.to_vec2());
        v.to_pos2()
    }
    /*
    pub fn backwards(&self) -> Rotation {
        match self {
            Self::R0 | Self::R180 => *self,
            Self::R90 => Self::R270,
            Self::R270 => Self::R90,
        }
    }
    */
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

#[derive(Debug, Clone)]
pub struct Transformations {
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub rotation: Rotation,
}

impl Default for Transformations {
    fn default() -> Self {
        Self {
            mirror_x: false,
            mirror_y: false,
            rotation: Rotation::R0,
        }
    }
}

impl Transformations {
    pub fn apply_mirror_x(mut pos: Pos2) -> Pos2 {
        pos.x = -pos.x;
        pos
    }
    pub fn apply_mirror_y(mut pos: Pos2) -> Pos2 {
        pos.y = -pos.y;
        pos
    }
    /*
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn get_rotation(&self) -> Rotation {
        self.rotation
    }

    pub fn get_mirror_x(&self) -> bool {
        self.mirror_x
    }

    pub fn get_mirror_y(&self) -> bool {
        self.mirror_y
    }


    pub fn get_converted_pos(&self, pos: Pos2) -> Pos2{
        let mut newpos = pos;
        if self.mirror_x {
            newpos.x = -newpos.x;
        }
        if self.mirror_y {
            newpos.y = -newpos.y;
        }
        newpos
    }
    pub fn get_converted_rect(&self, rect: Rect) -> Rect {
        let mut newrect = rect;
        if self.mirror_x {
            newrect.min.x = -newrect.min.x;
            newrect.max.x = -newrect.max.x;
        }
        if self.mirror_y {
            newrect.min.y = -newrect.min.y;
            newrect.max.y = -newrect.max.y;
        }
        newrect = self.rotation.rot_rect(&newrect);
        newrect
    }
    */

    pub fn ui_transformations(ui: &mut Ui, transformations: &mut Transformations, scene_rects: [&mut Rect; 2]) {
        ui.heading("Orientation");
        ui.group(|ui| {
            ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
            egui::Grid::new("layout_grid")
                .num_columns(2)
                .spacing([40.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    let before_mirror_x = transformations.mirror_x;
                    let before_mirror_y = transformations.mirror_y;
                    let before_rotation = transformations.rotation;

                    ui.add(egui::Checkbox::new(&mut transformations.mirror_x, "Mirror X"));
                    ui.add(egui::Checkbox::new(&mut transformations.mirror_y, "Mirror Y"));
                    ui.end_row();
                    ui.label("Rotation");
                    egui::ComboBox::from_id_salt("transformations_rotation")
                        .selected_text(format!("{:?}", transformations.rotation as i32))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut transformations.rotation, Rotation::R0, "0");
                            ui.selectable_value(&mut transformations.rotation, Rotation::R90, "90");
                            ui.selectable_value(&mut transformations.rotation, Rotation::R180, "180");
                            ui.selectable_value(&mut transformations.rotation, Rotation::R270, "270");
                        });
                    for rect in scene_rects {
                        let mut pos = rect.center();
                        let mut changed = false;
                        if before_mirror_x != transformations.mirror_x {
                            changed = true;
                            pos = Transformations::apply_mirror_x(pos);
                        }
                        if before_mirror_y != transformations.mirror_y {
                            changed = true;
                            pos = Transformations::apply_mirror_y(pos);
                        }
                        if before_rotation != transformations.rotation {
                            changed = true;
                            let diff = transformations.rotation.diff(before_rotation);
                            pos = diff.rot_pos(&pos);
                        }
                        if changed {
                            rect.set_center(pos);
                        }
                    }
                });
        });
    }

}
