use glam::{Vec3, Vec4};
use glium::{Display, Texture2d, glutin::surface::WindowSurface, texture::texture2d};
use uuid::Uuid;
use winit::platform::windows::Color;

use crate::{editor::node::NodeId, scene::{self, mesh::Mesh, scene::Scene}};

pub fn create_none_texture(
    tile_dimensions: [u8; 2],
    display: &Display<WindowSurface>,
) -> Result<Texture2d, glium::texture::TextureCreationError> {
    let tile_pixels: Vec<u8> = (0..tile_dimensions[1])
        .flat_map(|y| {
            (0..tile_dimensions[0]).flat_map(move |x| {
                if (x / 8 + y / 8) % 2 == 0 {
                    [128, 0, 128, 255]
                } else {
                    [0, 0, 0, 255]
                }
            })
        })
        .collect();

    let tile_image = glium::texture::RawImage2d::from_raw_rgba_reversed(
        &tile_pixels,
        (tile_dimensions[0] as u32, tile_dimensions[1] as u32),
    );
    glium::texture::Texture2d::new(display, tile_image)
}

pub struct Object {
    pub id: Uuid,
    pub node_id: NodeId,
    pub name: String,
    pub mesh: Mesh,
    pub visible: bool,

    pub color: Vec4,
    pub position: Option<Vec3>,
    pub rotation: Option<Vec3>,
    pub scale: Option<Vec3>,

    pub diffuse_tex: Option<Texture2d>,
    pub normal_map: Option<Texture2d>,
}

impl Object {
    pub fn new(name: String, mesh: Mesh, node_id: NodeId, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) -> Self {
        Self {
            id: Uuid::new_v4(),
            node_id,
            name,
            mesh,
            visible: true,

            color: Vec4::new(255.0, 255.0, 255.0, 255.0),
            position,
            rotation,
            scale,

            diffuse_tex: None,
            normal_map: None,
        }
    }

    // --- Setters --- //

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn set_diffuse_texture(&mut self, tex: Texture2d) {
        self.diffuse_tex = Some(tex);
    }

    pub fn set_normal_map_texture(&mut self, tex: Texture2d) {
        self.normal_map = Some(tex);
    }

    // --- Getters --- //

    pub fn get_diffuse_texture<'a>(&'a self, scene: &'a Scene) -> Option<&'a Texture2d> {
        Some(self.diffuse_tex.as_ref().unwrap_or(&scene.none_texture))
    }

    pub fn get_color(&self) -> Vec4 {
        self.color
    }
}
