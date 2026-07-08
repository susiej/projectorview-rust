use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::*;
use egui::{Ui, Grid, Modal, Id};
use mupdf::pdf::document::PdfLayerConfig;


#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Settings {
	pub geometry: GeometryConfig,
    pub calibration: CalibrationConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct GeometryConfig {
    pub height: f32,
    pub width: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub enum CalibrationUnit {
    Mms,
    Inches,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct CalibrationConfig {
    pub unit: CalibrationUnit,
    pub width_mm: i32,
    pub width_in_n: i32,
    pub width_in_p: i32,
}

type LayoutT = Vec<Vec<Option<usize>>>;
#[derive(Serialize, Deserialize, Debug)]
pub struct LayoutConfig {
    #[serde(default)]
    pub layout_type: LayoutType,
    pub start_page: usize,
    pub end_page: usize,
    pub columns: usize,
    pub rows: usize,
    pub custom_layout: LayoutT,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct LayerConfig {
    pub text: String,
    pub depth: u32,
    pub pdf_layer_config_ui_type: u32,
    pub selected: bool,
    pub locked: bool,
}

impl From<&PdfLayerConfig> for LayerConfig {
    fn from(val: &PdfLayerConfig) -> Self {
        Self {
            text: val.text.clone(),
            depth: val.depth,
            pdf_layer_config_ui_type: val.pdf_layer_config_ui_type,
            selected: val.selected,
            locked: val.locked,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PdfSettings {
    #[serde(default)]
    pub layout_type: LayoutType,
    pub start_page: usize,
    pub end_page: usize,
    pub columns: usize,
    pub rows: usize,
    pub custom_layout: LayoutT,
    pub trim_unit: TrimUnit,
    pub trims: Trims,
    #[serde(default)]
    pub layer_configs: Vec<LayerConfig>,
}

/// `Settings` implements `Default`
impl ::std::default::Default for Settings {
    fn default() -> Self { Self { 
		geometry: GeometryConfig {
			height: 500.0, 
			width: 600.0,
		},
        calibration: CalibrationConfig {
            unit: CalibrationUnit::Mms,
            width_mm: 1000,
            width_in_n: 40,
            width_in_p: 0,
        }
	} }
}

impl ::std::default::Default for PdfSettings {
    fn default() -> Self { Self { 
        layout_type: LayoutType::Columns,
        start_page: 1,
        end_page: 1,
        columns: 1,
        rows: 1,
        custom_layout: Vec::new(),
        trim_unit: TrimUnit::Cms,
        trims: Trims{left: 0.0, right: 0.0, top: 0.0, bottom: 0.0},
        layer_configs: Vec::new(),
	} }
}

impl PdfSettings {
    pub fn update(&mut self, layout_type: LayoutType, start_page: usize, end_page: usize, columns: usize, rows: usize, custom_layout: LayoutT, trim_unit: TrimUnit, trims: Trims, layer_configs: Vec<LayerConfig>) {
        self.layout_type = layout_type;
        self.start_page = start_page;
        self.end_page = end_page;
        self.columns = columns;
        self.rows = rows;
        self.custom_layout = custom_layout;
        self.trim_unit = trim_unit;
        self.trims = trims;
        self.layer_configs = layer_configs;
    }
}

