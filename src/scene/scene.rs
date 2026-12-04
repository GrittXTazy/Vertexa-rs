use glam::{EulerRot, Mat4, Quat, Vec3};
use glium::{Display, DrawParameters, Frame, Program, Surface, Texture2d, glutin::surface::WindowSurface, index::NoIndices, uniform,};
use imgui::Key::V;
use uuid::Uuid;
use crate::{Engine, editor::node::{self, BaseNode, NodeId}, scene::{mesh::Mesh, object::{Object, create_none_texture}}};

pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<[f32; 3]>,
    pub selected_object: Option<Uuid>,

    pub view: [[f32; 4]; 4],
    pub perspective: Option<[[f32; 4]; 4]>,

    pub none_texture: Texture2d,

    pub nodes: Vec<BaseNode>,
    pub next_node_id: u64,
}

impl Scene {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            selected_object: None,

            view: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            perspective: None,
            none_texture: create_none_texture([64, 64], &display).unwrap(),
            
            nodes: Vec::new(),
            next_node_id: 0,
        }
    }

    pub fn default_scene(&mut self, display: &Display<WindowSurface>) {
        let obj_node_id = self.new_object(
            "Object",
            Mesh::cube_with_buffer(display).expect("creating cube mesh"),
            None,
            None,
            None,
            Some(Vec3::new(1.0, 1.0, 1.0)),
        ).node_id.clone();

        self.new_object(
            "Object2",
            Mesh::cube_with_buffer(display).expect("creating cube mesh"),
            Some(obj_node_id),
            Some(Vec3::new(5.0, 0.0, 0.0)),
            None,
            None
        );
    }

    // --- Setters --- //

    pub fn get_node_by_node_id(&self, node_id: NodeId) -> Option<BaseNode> {
        self.nodes.iter().find(|node| node.id.0 == node_id.0).cloned()
    }

    pub fn get_object_by_node_id_mut(&mut self, node_id: NodeId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|object| object.node_id.0 == node_id.0)
    }

    pub fn get_object_by_node_id(&self, node_id: NodeId) -> Option<&Object> {
        self.objects.iter().find(|object| object.node_id.0 == node_id.0)
    }

    pub fn get_object_by_id_mut(&mut self, id: Uuid) -> Option<&mut Object> {
        self.objects.iter_mut().find(|object| object.id == id)
    }

    // --- --- //

    pub fn set_selected_object(&mut self, node_id: Option<NodeId>) {
        self.selected_object = node_id.and_then(|id| {
            self.objects.iter().find(|object| object.node_id.0 == id.0).map(|object| object.id)
        });
    }

    pub fn set_perspective(&mut self, perspective: &[[f32; 4]; 4]) {
        self.perspective = Some(*perspective);
    }

    pub fn set_view(&mut self, view: [[f32; 4]; 4]) {
        self.view = view;
    }

    pub fn new_object(&mut self, name: &str, mesh: Mesh, parent: Option<NodeId>, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) -> &Object {
        let node_id = NodeId(self.next_node_id);
        self.next_node_id += 1;

        let obj = Object::new(name.into(), mesh, node_id.clone(), position, rotation, scale);
        let mut node = BaseNode::new(node_id.clone(), name.into());

        if let Some(parent) = parent {
            if let Some(parent_node) = self.nodes.iter_mut().find(|node| node.id.0 == parent.0) {
                node.parent = Some(parent.clone());
                if !parent_node.childrens.iter().any(|child| child.0 == node_id.0) {
                    parent_node.childrens.push(node_id);
                }
            }
        }

        self.nodes.push(node);
        self.objects.push(obj);
        self.objects.last().unwrap()
    }

    pub fn new_light(&mut self, position: [f32; 3]) {
        self.lights.push(position);
    }

    pub fn draw(&self, target: &mut Frame, indices: &NoIndices, params: &DrawParameters, engine: &mut Engine) {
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

                engine.set_shader(None, None);
                if let Some(program) = &engine.program {
                    if Some(obj.id) != self.selected_object {
                        target.draw(shape, indices, program, &uniform! {
                            model: model.to_cols_array_2d(),
                            view: self.view,
                            perspective: self.perspective.unwrap_or([
                                [1.0, 0.0, 0.0, 0.0],
                                [0.0, 1.0, 0.0, 0.0],
                                [0.0, 0.0, 1.0, 0.0],
                                [0.0, 0.0, 0.0, 1.0],
                            ]),
                            u_color: obj.get_color().to_array(),
                            u_light: self.lights.first().copied().unwrap_or([0.0, 0.0, 0.0]),
                            diffuse_tex: obj.get_diffuse_texture(self).unwrap_or(&self.none_texture),
                            normal_tex: obj.normal_map.as_ref().unwrap_or(&self.none_texture),
                        }, params).unwrap();
                    } else {
                        target.draw(shape, indices, program, &uniform! {
                            model: model.to_cols_array_2d(),
                            view: self.view,
                            perspective: self.perspective.unwrap_or([
                                [1.0, 0.0, 0.0, 0.0],
                                [0.0, 1.0, 0.0, 0.0],
                                [0.0, 0.0, 1.0, 0.0],
                                [0.0, 0.0, 0.0, 1.0],
                            ]),
                            u_color: obj.get_color().to_array(),
                            u_light: self.lights.first().copied().unwrap_or([0.0, 0.0, 0.0]),
                            diffuse_tex: obj.get_diffuse_texture(self).unwrap_or(&self.none_texture),
                            normal_tex: obj.normal_map.as_ref().unwrap_or(&self.none_texture),
                        }, params).unwrap();
                    }
                }
            }
        }
    }
}
