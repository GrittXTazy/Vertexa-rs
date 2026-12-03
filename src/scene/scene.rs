use glam::{EulerRot, Mat4, Quat, Vec3};
use glium::{
    Display, DrawParameters, Frame, Program, Surface, Texture2d, glutin::{surface::WindowSurface}, index::NoIndices,
};

use crate::scene::{
    mesh::Mesh,
    object::{Object, create_none_texture},
};

pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<[f32; 3]>,

    pub view: [[f32; 4]; 4],
    pub perspective: Option<[[f32; 4]; 4]>,

    pub none_texture: Texture2d,
}

impl Scene {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),

            view: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            perspective: None,

            none_texture: create_none_texture([64, 64], &display).unwrap(),
        }
    }

    pub fn default_scene(&mut self, display: &Display<WindowSurface>) {
        self.new_object("Object", Mesh::cube_with_buffer(display).expect("creating cube mesh"), None, None, None);
    }

    pub fn set_perspective(&mut self, perspective: &[[f32; 4]; 4]) {
        self.perspective = Some(*perspective);
    }

    pub fn new_object(&mut self, name: &str, mesh: Mesh, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) {
        let obj = Object::new(name.into(), mesh, position, rotation, scale);
        self.objects.push(obj);
    }

    pub fn new_light(&mut self, position: [f32; 3]) {
        self.lights.push(position);
    }

    pub fn draw(&self, target: &mut Frame, indices: &NoIndices, program: &Program, params: &DrawParameters) {
        for obj in self.objects.iter().clone() {
            if let Some(shape) = &obj.mesh.shape {
                let position = obj.position.unwrap_or(Vec3::ZERO);
                let rotation = obj.rotation.unwrap_or(Vec3::ZERO);
                let scale = obj.scale.unwrap_or(Vec3::ONE);
                let model = Mat4::from_scale_rotation_translation(
                    scale,
                    Quat::from_euler(EulerRot::XYZ, rotation.x, rotation.y, rotation.z),
                    position,
                );

                target.draw(shape, indices, program, &uniform! {
                    model: model.to_cols_array_2d(),
                    view: self.view,
                    perspective: self.perspective.unwrap_or([
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]),
                    u_light: self.lights.first().copied().unwrap_or([0.0, 0.0, 0.0]),
                    diffuse_tex: obj.get_diffuse_texture(self).unwrap_or(&self.none_texture),
                    normal_tex: obj.normal_map.as_ref().unwrap_or(&self.none_texture),
                }, params).unwrap();
            }
        }
    }
}
