#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![allow(unused_imports)]

use eframe::{egui, App, Frame};
use egui::{Rect, Ui, Grid, Modal, Id};
use std::sync::{Arc, Mutex};
use crate::*;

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
    pdf: Option<Arc<Pdf>>,
    c_imgs: Vec<egui::ColorImage>,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum LayoutType {
    Columns,
    Rows,
    Custom,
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
            pdf: None,
            c_imgs: Vec::new(),
		}
    }

    pub fn set_pdf(&mut self, pdf: Option<Arc<Pdf>>) {
        self.pdf = pdf;
        if let Some(p) = self.pdf.clone() {
            self.c_imgs = p.create_images(Some(0.1), Some(1.0));
        }
        else {
            self.c_imgs = Vec::new();
        }
    }

    pub fn set_num_pages(&mut self, num_pages: usize) {
        self.num_pages = num_pages;
        self.set_end_page(num_pages);
    }

    pub fn set_end_page(&mut self, end_page: usize) {
        self.end_page = end_page;
    }

    pub fn get_end_page(&self) -> usize {
        self.end_page.min(self.num_pages).max(1)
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

    pub fn ui_pdf_layout(ui: &mut Ui, pdf_layout: &mut PdfLayout) {
        ui.group(|ui| {
            egui::Grid::new("my_grid")
                .num_columns(2)
                .spacing([40.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Layout");
                    egui::ComboBox::from_label("")
                        .selected_text(format!("{:?}", pdf_layout.layout_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Columns, "Columns");
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Rows, "Rows");
                            ui.selectable_value(&mut pdf_layout.layout_type, LayoutType::Custom, "Custom");

                    });
                    ui.end_row();
                    let num_pages = pdf_layout.num_pages;
                    let end_text = format!("End page (max: {})", num_pages);
                    match pdf_layout.layout_type {
                        LayoutType::Columns => {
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
                        LayoutType::Rows => {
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
                            }
                        },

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
                ui.horizontal(|ui| {
                    ui.group(|ui| {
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

								if pdf_layout.c_imgs.len() > 0 {
									egui::ScrollArea::vertical()
										.auto_shrink([true, false]) // Keeps scroll area from shrinking to content
										.show(ui, |ui| {
											for (i, img) in pdf_layout.c_imgs.iter().enumerate() {
                                                let texture: egui::TextureHandle = ui.ctx().load_texture("page_{i}", pdf_layout.c_imgs[i].clone(), Default::default());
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
								}
                            if ui.button("Close").clicked() {
                                pdf_layout.custom_layout_open = false;
                            };
                        });
                    });
                    ui.group(|ui| {
                        if pdf_layout.c_imgs.len() > 0 {
                            egui::Grid::new("layout_grid").show(ui, |ui| {
                                for (r, row) in pdf_layout.custom_layout.iter_mut().enumerate() {
                                    for (c, v) in row.iter_mut().enumerate() {
                                        let mut colour = egui::Color32::BLACK;
                                        let mut c_img = pdf_layout.c_imgs[0].clone();
                                        if let Some(i) = v {
                                            colour = egui::Color32::WHITE;
                                            c_img = pdf_layout.c_imgs[*i as usize].clone();
                                        }
                                        let texture: egui::TextureHandle = ui.ctx().load_texture("page", c_img, Default::default());
                                        let size = texture.size_vec2();
										let frame = egui::Frame::NONE
				                            .fill(colour);

                                        let (_, payload): (_, Option<Arc<usize>>) = ui.dnd_drop_zone(frame, |ui| {
                                            if v.is_some() {
                                                let sized_texture = egui::load::SizedTexture::new(texture.id(), size);
                                                let resp = ui.add(
                                                    egui::Image::new(sized_texture)
                                                );
                                                if let Some(i) = v {
                                                    ui.allocate_ui_at_rect(resp.rect, |ui| {
                                                        ui.centered_and_justified(|ui| {
                                                            ui.label(egui::RichText::new(format!("{}", *i + 1)).size(30.0).color(egui::Color32::WHITE));
                                                        });
                                                    });
                                                }

                                            }
                                            else {
                                                ui.set_min_size(size);
                                                ui.set_max_size(size);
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
