use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Settings {
	pub geometry: GeometryConfig,
}

#[derive(Serialize, Deserialize)]
pub struct GeometryConfig {
    pub height: f32,
    pub width: f32,
}

/// `Settings` implements `Default`
impl ::std::default::Default for Settings {
    fn default() -> Self { Self { 
		geometry: GeometryConfig {
			height: 500.0, 
			width: 600.0,
		},
	} }
}

//fn main() -> Result<(), confy::ConfyError> {
    //let cfg: Settings = confy::load("ProjectorView", None)?;
//    Ok(())
//}
