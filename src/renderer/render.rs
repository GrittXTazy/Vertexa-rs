use std::{collections::HashMap, rc::Rc};
use glam::{Mat4, Vec3, Vec4};

use crate::math::vertex::Vertex;
use crate::{
    editor::interface::MainUi,
    scene::{fly_camera::FlyCamera, mesh::InstanceAttr, scene::Scene},
};
use glium::{Display, DrawParameters, Frame, Program, Surface, Texture2d, VertexBuffer, index::NoIndices};
use glutin::surface::WindowSurface;
use winit::window::Window;

pub struct EnigneRenderer {
    indices: NoIndices,

    program: Program,
    default_vertex_shader: String,
    default_fragment_shader: String,
    draw_parameters: DrawParameters<'static>,

    groups: HashMap<(usize, usize), InstanceGroup>,
}

struct InstanceGroup {
    shape: Rc<VertexBuffer<Vertex>>,
    texture: Option<Rc<Texture2d>>,
    transforms: Vec<(Vec3, Vec3, Vec3, Vec4)>,
    instances: Vec<InstanceAttr>,
    buffer: Option<VertexBuffer<InstanceAttr>>,
    used: usize,
    dirty: bool,
}

impl EnigneRenderer {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        let default_vertex_shader = include_str!("shaders/default/vertex.glsl");
        let default_fragment_shader = include_str!("shaders/default/fragment.glsl");

        let program = Program::from_source(
            display,
            &default_vertex_shader,
            &default_fragment_shader,
            None,
        )
        .expect("Cant");
        Self {
            indices: glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList),

            program,
            default_vertex_shader: default_vertex_shader.to_owned(),
            default_fragment_shader: default_fragment_shader.to_owned(),
            draw_parameters: glium::DrawParameters {
                depth: glium::Depth {
                    test: glium::draw_parameters::DepthTest::IfLess,
                    write: true,
                    ..Default::default()
                },
                backface_culling: glium::BackfaceCullingMode::CullClockwise,
                ..Default::default()
            },

            groups: HashMap::new(),
        }
    }

    pub fn draw_scene<F: glium::backend::Facade>(&mut self, target_frame: &mut Frame, scene: &Scene, display: &F, camera: &FlyCamera) {
        target_frame.clear_color_and_depth((0.2, 0.2, 0.2, 1.0), 1.0);

        let clip = Mat4::from_cols_array_2d(&scene.perspective.unwrap_or(scene.default_perspective))
            * Mat4::from_cols_array_2d(&scene.view);
        let rows = clip.transpose();
        let rows = [rows.x_axis, rows.y_axis, rows.z_axis, rows.w_axis];
        let planes = [
            rows[3] + rows[0], rows[3] - rows[0],
            rows[3] + rows[1], rows[3] - rows[1],
            rows[3] + rows[2], rows[3] - rows[2],
        ].map(|plane| {
            let length = plane.truncate().length();
            if length > 0.0 { plane / length } else { plane }
        });

        for group in self.groups.values_mut() {
            group.used = 0;
            group.dirty = false;
        }
        for obj in &scene.objects {
            if !obj.visible {
                continue;
            }
            // A sphere around the mesh origin remains conservative under rotation.
            let radius = obj.mesh.bounds_radius() * obj.scale.abs().max_element();
            let center = obj.position.extend(1.0);
            if planes.iter().any(|plane| plane.dot(center) < -radius) {
                continue;
            }
            if let Some(shape) = &obj.mesh.shape {
                let texture = obj.material.diffuse.as_ref();
                let key = (Rc::as_ptr(shape) as usize, texture.map_or(0, |tex| Rc::as_ptr(tex) as usize));
                let group = self.groups.entry(key).or_insert_with(|| InstanceGroup {
                    shape: Rc::clone(shape),
                    texture: texture.cloned(),
                    transforms: Vec::new(),
                    instances: Vec::new(),
                    buffer: None,
                    used: 0,
                    dirty: false,
                });
                let transform = (obj.position, obj.rotation, obj.scale, obj.color);
                let index = group.used;
                if index == group.transforms.len() {
                    group.transforms.push(transform);
                    group.instances.push(InstanceAttr::from_object(obj));
                    group.dirty = true;
                } else if group.transforms[index] != transform {
                    group.transforms[index] = transform;
                    group.instances[index] = InstanceAttr::from_object(obj);
                    group.dirty = true;
                }
                group.used += 1;
            }
        }

        self.groups.retain(|_, group| group.used != 0);
        for group in self.groups.values_mut() {
            group.transforms.truncate(group.used);
            group.instances.truncate(group.used);
            if group.buffer.as_ref().is_none_or(|buffer| buffer.len() < group.used) {
                group.buffer = Some(
                    VertexBuffer::empty_dynamic(display, group.used.next_power_of_two())
                        .expect("instance buffer"),
                );
                group.dirty = true;
            }
            let buffer = group.buffer.as_mut().unwrap();
            if group.dirty {
                buffer.slice_mut(..group.used).unwrap().write(&group.instances);
            }

            target_frame.draw(
                (&*group.shape, buffer.slice(..group.used).unwrap().per_instance().unwrap()),
                &self.indices,
                &self.program,
                &glium::uniform! {
                    view:         scene.view,
                    perspective:  scene.perspective.unwrap_or(scene.default_perspective),
                    diffuse_tex:  group.texture.as_deref().unwrap_or(&scene.none_texture),
                },
                &self.draw_parameters,
            ).expect("draw instanced");
        }
    }

    pub fn draw_ui(&self, target_frame: &mut Frame, editor: &mut MainUi, window: &Window, scene: &Scene, display: &Display<WindowSurface>) {
        editor.draw(scene, display);

        let draw_data = editor.imgui_context.render();
        if draw_data.draw_lists_count() > 0 {
            editor.imgui_renderer.render(target_frame, draw_data).expect("rendering ImGui");
        }
    }

    pub fn draw_debug(&self) {
        return;
    }

    pub fn set_shader(&mut self, vertex_shader: Option<String>, fragment_shader: Option<String>) {
        if let Some(vertex_shader) = vertex_shader {
            self.default_vertex_shader = vertex_shader;
        };

        if let Some(fragment_shader) = fragment_shader {
            self.default_fragment_shader = fragment_shader;
        }
    }

    pub fn set_program(&mut self, program: Program) {
        self.program = program;
    }

    pub fn get_vertex_shader(&self) -> String {
        self.default_vertex_shader.clone()
    }

    pub fn get_fragment_shader(&self) -> String {
        self.default_fragment_shader.clone()
    }
}
