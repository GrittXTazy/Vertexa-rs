use glium::Texture2d;
use uuid::Uuid;
use std::{path::PathBuf, rc::Rc};

#[derive(Debug, Clone)]
pub struct MaterialMesh{
    pub id: Uuid,
    pub metalness: f32,
    pub roughness: f32,
    pub emissive_color: [f32; 4],
    pub emissive_intensity: f32,
    pub transmission: f32,

    pub normal_map: Option<Rc<Texture2d>>,
    pub diffuse: Option<Rc<Texture2d>>,
    pub diffuse_path: Option<PathBuf>,
}
