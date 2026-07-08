use serde::{Serialize, Deserialize};
use std::collections::HashMap;


#[derive(Serialize, Deserialize)]
pub struct Settings {
	pub geometry: GeometryConfig,
    #[serde(default)]
    pub layouts: HashMap<String, LayoutConfig>,
}

#[derive(Serialize, Deserialize)]
pub struct GeometryConfig {
    pub height: f32,
    pub width: f32,
}

type LayoutT = Vec<Vec<Option<usize>>>;
#[derive(Serialize, Deserialize, Debug)]
pub struct LayoutConfig {
    pub start_page: usize,
    pub end_page: usize,
    pub columns: usize,
    pub rows: usize,
    pub custom_layout: LayoutT,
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

//fn main() -> Result<(), confy::ConfyError> {
    //let cfg: Settings = confy::load("ProjectorView", None)?;
//    Ok(())
//}
