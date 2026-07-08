#![allow(unused_imports)]
use egui::{ColorImage, TextureHandle, Pos2};
use std::time::Instant;
use rayon::prelude::*;

const STEP_SIZE : usize = 5000;

#[derive(Clone)]
pub struct PositionedTexture {
    pub pos: Pos2,
    pub width: f32,
    pub height: f32,
    pub texture: TextureHandle,
}

#[derive(Clone)]
pub struct PageTextures {
    pub pos_textures: Vec<PositionedTexture>,
    pub width: f32,
    pub height: f32,
}

impl PageTextures {
    pub fn new(ctx: &egui::Context, c_img: ColorImage, base_label: &str) -> Self {
        let w = c_img.width();
        let h = c_img.height();
        let mut x = 0;
        let mut positions = Vec::new();
        while x < w {
            let mut y = 0;
            while y < h {
                let diff_x = w - x;
                let diff_y = h - y;
                let width = diff_x.min(STEP_SIZE);
                let height = diff_y.min(STEP_SIZE);
                positions.push((x, y, width, height));

                y += STEP_SIZE;
            }
            x += STEP_SIZE;
        }
        let pos_textures: Vec<_> = positions.into_par_iter().map(|(x, y, width, height)| {
            let id = format!("{base_label}__{x}_{y}");
            let new_img = c_img.region_by_pixels([x, y], [width, height]);
            let tex = ctx.load_texture(id, new_img, Default::default());
            PositionedTexture{pos: Pos2{x: x as f32, y: y as f32}, width: width as f32, height: height as f32, texture: tex}
        }).collect();

        //for p_tex in pos_textures.clone() {
        //    println!("x {} y {} width {} height {}", p_tex.x, p_tex.y, p_tex.width, p_tex.height);
        //}
        Self {
            pos_textures,
            width: w as f32,
            height: h as f32,
        }
    }
}
