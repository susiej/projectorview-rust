use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::*;


#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
	pub geometry: GeometryConfig,
    #[serde(default)]
    pub layouts: HashMap<String, LayoutConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeometryConfig {
    pub height: f32,
    pub width: f32,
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
}

/// `Settings` implements `Default`
impl ::std::default::Default for Settings {
    fn default() -> Self { Self { 
		geometry: GeometryConfig {
			height: 500.0, 
			width: 600.0,
		},
        layouts: HashMap::new(),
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
        trims: Trims{left: 0.0, right: 0.0, top: 0.0, bottom: 0.0}
	} }
}

impl PdfSettings {
    pub fn update(&mut self, layout_type: LayoutType, start_page: usize, end_page: usize, columns: usize, rows: usize, custom_layout: LayoutT, trim_unit: TrimUnit, trims: Trims) {
        self.layout_type = layout_type;
        self.start_page = start_page;
        self.end_page = end_page;
        self.columns = columns;
        self.rows = rows;
        self.custom_layout = custom_layout;
        self.trim_unit = trim_unit;
        self.trims = trims;

    }
}
//fn main() -> Result<(), confy::ConfyError> {
    //let cfg: Settings = confy::load("ProjectorView", None)?;
//    Ok(())
//}
