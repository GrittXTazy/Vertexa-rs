use glam::{Vec3, Vec4};
use glium::{Display, Texture2d, glutin::surface::WindowSurface};
use rapier3d::{dynamics::RigidBodyHandle, geometry::ColliderHandle, glamx::Quat, pipeline::PhysicsWorld};
use uuid::Uuid;

use crate::{editor::node::NodeId, scene::{material_mesh::MaterialMesh, mesh::Mesh, scene::Scene}};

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

#[derive(Debug)]
pub struct Object {
    pub id: Uuid,
    pub node_id: NodeId,
    pub name: String,
    pub mesh: Mesh,

    pub collider_handle: ColliderHandle,
    pub rigidbody_handle: RigidBodyHandle,

    pub visible: bool,
    pub color: Vec4,
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,

    pub material: MaterialMesh,
}

impl Object {
    pub fn new(name: String, mesh: Mesh, collider_handle: ColliderHandle, rigidbody_handle: RigidBodyHandle, node_id: NodeId, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) -> Self {
        Self {  
            id: Uuid::new_v4(),
            node_id,
            name,
            mesh,
            rigidbody_handle,
            collider_handle,

            visible: true,
            color: Vec4::new(0.0, 0.0, 0.0, 255.0),
            position: position.unwrap_or(Vec3::ZERO),
            rotation: rotation.unwrap_or(Vec3::ZERO),
            scale: scale.unwrap_or(Vec3::ONE),

            material: MaterialMesh {
                id: Uuid::new_v4(),
                metalness: 0.5, 
                roughness: 0.5, 
                emissive_color: [0.0, 0.0, 0.0, 0.0], 
                emissive_intensity: 0.0, 
                transmission: 0.0, 
                normal_map: None, 
                diffuse: None,
                diffuse_path: None,
            },
        }
    }

    pub fn update(&mut self, _dt: f32, world: &PhysicsWorld) {
        let body = &world.bodies[self.rigidbody_handle];

        let t = body.translation();
        let (rx, ry, rz) = body.rotation().to_euler(rapier3d::glamx::EulerRot::XYZ);
        self.position = Vec3::new(t.x, t.y, t.z);
        self.rotation = Vec3::new(rx, ry, rz);
    }

    // --- Setters --- //

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn set_diffuse_texture(&mut self, tex: Texture2d) {
        self.material.diffuse = Some(tex.into());
    }

    pub fn set_normal_map_texture(&mut self, tex: Texture2d) {
        self.material.normal_map = Some(tex.into());
    }

    // --- Getters --- //

    pub fn get_diffuse_texture<'a>(&'a self, scene: &'a Scene) -> Option<&'a Texture2d> {
        Some(self.material.diffuse.as_ref().map_or(&scene.none_texture, |v| v))
    }

    pub fn get_color(&self) -> Vec4 {
        Vec4::from_array(self.color.to_array())
    }
}
