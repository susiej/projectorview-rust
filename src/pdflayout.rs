#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![allow(unused_imports)]

use serde::{Serialize, Deserialize};
use eframe::{egui, App, Frame};
use egui::{Rect, Ui, Grid, Modal, Id};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::*;
use rayon::prelude::*;

type LayoutT = Vec<Vec<Option<usize>>>;
//type LayoutRow = Vec<Option<usize>>;

#[derive(Debug)]
pub struct PdfLayout {
    start_page: usize,
    end_page: usize,
    num_pages: usize,
    pub layout_type: LayoutType,
    columns: usize,
    rows: usize,
    custom_layout: LayoutT,
    custom_layout_open: bool,
    show_layout_numbers: bool,
    pdf: Option<Arc<Mutex<Pdf>>>,
    c_imgs: Vec<egui::ColorImage>,
    pub needs_update: bool,
}

#[derive(Debug, Clone, PartialEq, Copy, Serialize, Deserialize)]
pub enum LayoutType {
    Rows,
    Columns,
    Custom,
}
impl Default for LayoutType {
        fn default() -> Self { LayoutType::Columns }
}

impl Default for PdfLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfLayout {
    pub fn new() -> Self {
        Self {
			start_page: 1,
			end_page: 1,
            num_pages: 1,
            layout_type: LayoutType::Columns,
            columns: 1,
            rows: 1,
            custom_layout: vec![],
            custom_layout_open: false,
            show_layout_numbers: false,
            pdf: None,
            c_imgs: Vec::new(),
            needs_update: false,
		}
    }

    pub fn set_pdf(&mut self, pdf: Option<Arc<Mutex<Pdf>>>) {
        self.pdf = pdf;
        if let Some(p) = self.pdf.clone() {
            self.c_imgs = p.lock().unwrap().create_images(Some(0.1), false, 1.0);
        }
        else {
            self.c_imgs = Vec::new();
        }
    }

    pub fn get_textures(&self, ctx: &egui::Context) -> Vec<egui::TextureHandle> {
        /*
        let mut textures: Vec<egui::TextureHandle> = Vec::new();
        for (i, img) in self.c_imgs.iter().enumerate() {
            let id = format!("layout_page_{i}");
            let texture: egui::TextureHandle = ctx.load_texture(id, img.clone(), Default::default());
            textures.push(texture);
        }
        */
        let textures: Vec<egui::TextureHandle> = (&self.c_imgs).into_par_iter()
            .enumerate()
            .map(|(i, img)| {
                let id = format!("layout_page_{i}");
                return ctx.load_texture(id, img.clone(), Default::default());
            }).collect();
        return textures;
    }

    pub fn get_needs_update(&self) -> bool {
        return self.needs_update;
    }

    pub fn set_needs_update(&mut self, needs_update: bool) {
        self.needs_update = needs_update;
    }

    pub fn get_custom_layout(&self) -> LayoutT {
        return self.custom_layout.clone();
    }

    pub fn get_layout_type(&self) -> LayoutType {
        return self.layout_type;
    }

    pub fn set_layout_type(&mut self, layout_type: LayoutType) {
        self.layout_type = layout_type;
    }

    pub fn set_num_pages(&mut self, num_pages: usize) {
        self.num_pages = num_pages;
    }

    pub fn set_end_page(&mut self, end_page: usize) {
        self.end_page = end_page;
    }

    pub fn get_end_page(&self) -> usize {
        self.end_page.min(self.num_pages).max(1)
    }

    pub fn set_start_page(&mut self, start_page: usize) {
        self.start_page = start_page;
    }

    pub fn get_start_page(&self) -> usize {
        self.start_page.max(1)
    }

    pub fn get_columns(&self) -> usize {
        self.columns.max(0)
    }

    pub fn get_rows(&self) -> usize {
        self.rows.max(0)
    }

    pub fn set_columns(&mut self, columns: usize) {
        self.columns = columns;
    }

    pub fn set_rows(&mut self, rows: usize) {
        self.rows = rows;
    }

    pub fn set_custom_layout(&mut self, custom_layout: LayoutT) {
        self.custom_layout = custom_layout;
    }

    pub fn ui_pdf_layout(ui: &mut Ui, pdf_layout: &mut PdfLayout, textures: &Vec<egui::TextureHandle>) {
        ui.group(|ui| {
            ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
            egui::Grid::new("layout_grid")
                .num_columns(2)
                .spacing([40.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    let before_type = pdf_layout.layout_type;
                    ui.label("Layout");
                    egui::ComboBox::from_id_salt("pdf_layout_type")
                        .selected_text(format!("{:?}", pdf_layout.layout_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Rows, "Rows");
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Columns, "Columns");
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Custom, "Custom");

                    });
                    ui.end_row();

                    let num_pages = pdf_layout.num_pages;
                    let end_text = format!("End page (max: {})", num_pages);
                    let before_start_page = pdf_layout.start_page;
                    let before_end_page = pdf_layout.end_page;
                    let before_columns = pdf_layout.columns;
                    let before_rows = pdf_layout.rows;
                    match pdf_layout.layout_type {
                        LayoutType::Rows => {
                            ui.label("Start page");
                            ui.add(egui::DragValue::new(&mut pdf_layout.start_page).speed(1.0).range(1..=num_pages));
                            ui.end_row();

                            ui.label(end_text);
                            ui.add(egui::DragValue::new(&mut pdf_layout.end_page).speed(1.0).range(1..=num_pages).clamp_existing_to_range(true));
                            ui.end_row();

                            ui.label("Columns");
                            ui.add(egui::DragValue::new(&mut pdf_layout.columns).speed(1.0).range(1..=50));
                            ui.end_row();

                        },
                        LayoutType::Columns => {
                            ui.label("Start page");
                            ui.add(egui::DragValue::new(&mut pdf_layout.end_page).speed(1.0).range(1..=num_pages));
                            ui.end_row();

                            ui.label(end_text);
                            ui.add(egui::DragValue::new(&mut pdf_layout.start_page).speed(1.0).range(1..=num_pages));
                            ui.end_row();

                            ui.label("Rows");
                            ui.add(egui::DragValue::new(&mut pdf_layout.rows).speed(1.0).range(1..=50));
                            ui.end_row();
                        },
                        LayoutType::Custom => {
                            if ui.button("Customise").clicked() {
                                pdf_layout.custom_layout_open = true;
                                pdf_layout.needs_update = true;
                            }
                        },

                    }
                    if before_rows != pdf_layout.rows || before_columns != pdf_layout.columns || before_start_page != pdf_layout.start_page || before_end_page != pdf_layout.end_page || before_type != pdf_layout.layout_type {
                        pdf_layout.needs_update = true;
                    }
                }
            );
        });


        if pdf_layout.custom_layout_open {
            let _ = Modal::new(Id::new("Customise")).show(ui.ctx(), |ui| {
                let rows = pdf_layout.custom_layout.len();
                let cols = if rows > 0 { pdf_layout.custom_layout[0].len() } else { 0 };
                let mut current_cols = cols;
                let mut current_rows = rows;
                ui.heading("Custom Layout");
                ui.set_width(1000.0);
                ui.set_height(500.0);
                ui.add_space(30.0);
                ui.horizontal_top(|ui| {
                    ui.group(|ui| {
                        ui.set_min_height(450.0);
                        ui.vertical(|ui| {
                            egui::Grid::new("col_row_grid")
                                .num_columns(2)
                                .spacing([40.0, 4.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label("Rows");
                                    ui.add(egui::DragValue::new(&mut current_rows).speed(1.0).range(0..=50));
                                    ui.end_row();
                                    ui.label("Columns");
                                    ui.add(egui::DragValue::new(&mut current_cols).speed(1.0).range(0..=50));
                                    ui.end_row();
                                });
                                ui.add(egui::Checkbox::new(&mut pdf_layout.show_layout_numbers, "Show numbers"));
                                ui.end_row();

								if textures.len() > 0 {
                                    ui.add_space(20.0);
									egui::ScrollArea::vertical()
										.auto_shrink([true, false]) // Keeps scroll area from shrinking to content
										.show(ui, |ui| {

											for (i, texture) in textures.iter().enumerate() {
                                                //let texture: egui::TextureHandle = ui.ctx().load_texture("page_{i}", pdf_layout.c_imgs[i].clone(), Default::default());
                                                //let texture = textures[i].clone();
                                                let size = texture.size_vec2();
                                                let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                                                ui.group(|ui| {
                                                    ui.horizontal(|ui| {
                                                        let id = format!("item_{i}");
                                                        ui.dnd_drag_source(id.into(), i, |ui| {
                                                            ui.add(
                                                                egui::Image::new(sized_texture)
                                                            );
                                                            //.dnd_set_drag_payload(i);
                                                        });

                                                        ui.label(format!("{}", i + 1));
                                                    });
                                                });
											}
										});
                                    ui.add_space(20.0);
								}
                            if ui.button("Close").clicked() {
                                pdf_layout.custom_layout_open = false;
                                pdf_layout.needs_update = true;
                            };
                        });
                    });
                    ui.group(|ui| {
                        if pdf_layout.c_imgs.len() > 0 {
                            egui::Grid::new("layout_grid").show(ui, |ui| {
                                for (_, row) in pdf_layout.custom_layout.iter_mut().enumerate() {
                                    for (_, v) in row.iter_mut().enumerate() {
										let frame = egui::Frame::NONE;

                                        let (_, payload): (_, Option<Arc<usize>>) = ui.dnd_drop_zone(frame, |ui| {
                                            if v.is_some() {
                                                let texture = textures[v.unwrap() as usize].clone();
                                                let size = texture.size_vec2();
                                                let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                                                let resp = ui.add(
                                                    egui::Image::new(sized_texture).sense(egui::Sense::click())
                                                );

                                                if let Some(i) = v {
                                                    let ub = egui::UiBuilder::default().max_rect(resp.rect);
                                                    ui.scope_builder(ub.clone(), |ui| {
                                                        if pdf_layout.show_layout_numbers {
                                                            ui.centered_and_justified(|ui| {
                                                                ui.label(egui::RichText::new(format!("{}", *i + 1)).size(30.0).color(egui::Color32::GREEN));
                                                            });
                                                        }
                                                    });
                                                    ui.scope_builder(ub.clone(), |ui| {
                                                        ui.horizontal_top(|ui| {
                                                        if ui.add(egui::Button::new("x")
                                                            .fill(egui::Color32::BLACK))
                                                            .clicked() {
                                                            *v = None;
                                                        }
                                                        });
                                                    });
                                                }

                                            }
                                            else {
                                                if textures.len() != 0 {
                                                    let texture = textures[0].clone();
                                                    let size = texture.size_vec2();
                                                    ui.set_min_size(size);
                                                    ui.set_max_size(size);
                                                }
                                            }
                                        });
                                        

                                        if let Some(payload) = payload {
                                            *v = Some((*payload).clone());
                                        }

                                        

                                    }
                                    ui.end_row();
                                }
                            });
                        }
                    });

                });

                // make sure these don't go negative
                current_cols = current_cols.max(0);
                current_rows = current_rows.max(0);

                while pdf_layout.custom_layout.len() < current_rows {
                    pdf_layout.custom_layout.push(Vec::new());
                }
                while pdf_layout.custom_layout.len() > current_rows {
                    pdf_layout.custom_layout.pop();
                }

                for (_i, row) in pdf_layout.custom_layout.iter_mut().enumerate() {
                    while row.len() < current_cols {
                       row.push(None);
                    }
                    while row.len() > current_cols {
                        row.pop();
                    }
                }




            }); // end modal
        } // end if custom layout



    }


}
