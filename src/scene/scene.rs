<<<<<<< Updated upstream
use glam::{EulerRot, Mat4, Quat, Vec3};
use glium::{Display, DrawParameters, Frame, Program, Surface, Texture2d, glutin::{surface::WindowSurface}, index::NoIndices,};
use egui_glium::egui_winit::egui::Key::O;
use crate::{editor::node::{self, BaseNode, NodeId}, scene::{mesh::Mesh, object::{Object, create_none_texture}}};
=======
use crate::{
    Engine,
    editor::node::{BaseNode, NodeId},
    scene::{
        mesh::Mesh,
        object::{Object, create_none_texture},
    },
};
use glam::{EulerRot, Mat4, Quat, Vec3, Vec4};
use glium::{
    Display, DrawParameters, Frame, Surface, Texture2d, glutin::surface::WindowSurface,
    index::NoIndices, uniform,
};
use rapier3d::{
    dynamics::{RigidBodyBuilder, RigidBodyType},
    geometry::ColliderBuilder,
    pipeline::PhysicsWorld,
};
use uuid::Uuid;

fn scaled_mesh_vertices(mesh: &Mesh, scale: Vec3) -> Vec<rapier3d::math::Vector> {
    mesh.vertices
        .iter()
        .map(|vertex| {
            rapier3d::math::Vector::new(
                vertex.position[0] * scale.x,
                vertex.position[1] * scale.y,
                vertex.position[2] * scale.z,
            )
        })
        .collect()
}

fn mesh_triangle_indices(mesh: &Mesh) -> Vec<[u32; 3]> {
    assert_eq!(
        mesh.vertices.len() % 3,
        0,
        "mesh vertex count must be divisible by 3 for triangle-list collision geometry"
    );

    (0..mesh.vertices.len())
        .step_by(3)
        .map(|index| {
            let first = u32::try_from(index).expect("mesh vertex index exceeds u32");
            [first, first + 1, first + 2]
        })
        .collect()
}
>>>>>>> Stashed changes

pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<[f32; 3]>,
<<<<<<< Updated upstream
=======
    pub world: PhysicsWorld,
    pub selected_object: Option<Uuid>,
>>>>>>> Stashed changes

    pub view: [[f32; 4]; 4],
    pub perspective: Option<[[f32; 4]; 4]>,
    pub default_perspective: [[f32; 4]; 4],

    pub none_texture: Texture2d,

    pub nodes: Vec<BaseNode>,
    pub next_node_id: u64,
}

impl Scene {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
<<<<<<< Updated upstream
=======
            world: PhysicsWorld::new(),
            selected_object: None,
>>>>>>> Stashed changes

            view: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            perspective: None,
            default_perspective: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            none_texture: create_none_texture([64, 64], &display).unwrap(),

            nodes: Vec::new(),
            next_node_id: 0,
        }
    }

    pub fn default_scene(&mut self, display: &Display<WindowSurface>) {
        // /self.world.gravity = rapier3d::math::Vec3::new(0.0, 0.0, 0.0);

        self.new_object(
            "Object",
            Mesh::cube_with_buffer(display).expect("creating cube mesh"),
            None,
            None,
            None,
<<<<<<< Updated upstream
            None
        ).node_id.clone();
=======
            Some(Vec3::new(1.0, 1.0, 1.0)),
            Some(RigidBodyType::Dynamic),
        );
>>>>>>> Stashed changes

        self.new_object(
            "Object",
            Mesh::cube_with_buffer(display).expect("creating cube mesh"),
<<<<<<< Updated upstream
            Some(obj_node_id),
            None,
=======
>>>>>>> Stashed changes
            None,
            Some(Vec3::new(0.0, -3.0, 0.0)),
            None,
            Some(Vec3::new(10.0, 0.1, 10.0)),
            Some(RigidBodyType::Fixed),
        );

        self.new_object("Skybox", Mesh::Sphere(), None, None, None, None, None);
    }

<<<<<<< Updated upstream
=======
    // --- Getters --- //

>>>>>>> Stashed changes
    pub fn get_node_by_node_id(&self, node_id: NodeId) -> Option<BaseNode> {
        self.nodes
            .iter()
            .find(|node| node.id.0 == node_id.0)
            .cloned()
    }

    pub fn get_object_by_node_id_mut(&mut self, node_id: NodeId) -> Option<&mut Object> {
        self.objects
            .iter_mut()
            .find(|object| object.node_id.0 == node_id.0)
    }

<<<<<<< Updated upstream
=======
    pub fn get_object_by_node_id(&self, node_id: NodeId) -> Option<&Object> {
        self.objects
            .iter()
            .find(|object| object.node_id.0 == node_id.0)
    }

    pub fn get_object_by_id_mut(&mut self, id: Uuid) -> Option<&mut Object> {
        self.objects.iter_mut().find(|object| object.id == id)
    }

    pub fn get_object_by_material_id(&mut self, id: Uuid) -> Option<&Object> {
        self.objects.iter().find(|object| object.material.id == id)
    }

    // --- Setters --- //

    pub fn set_selected_object(&mut self, node_id: Option<NodeId>) {
        self.selected_object = node_id.and_then(|id| {
            self.objects
                .iter()
                .find(|object| object.node_id.0 == id.0)
                .map(|object| object.id)
        });
    }

>>>>>>> Stashed changes
    pub fn set_perspective(&mut self, perspective: &[[f32; 4]; 4]) {
        self.perspective = Some(*perspective);
    }

<<<<<<< Updated upstream
    pub fn new_object(&mut self, name: &str, mesh: Mesh, parent: Option<NodeId>, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) -> &Object {
=======
    pub fn set_view(&mut self, view: [[f32; 4]; 4]) {
        self.view = view;
    }

    pub fn new_object(&mut self, name: &str, mesh: Mesh, parent: Option<NodeId>, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>, body_type: Option<RigidBodyType>) -> &Object {
>>>>>>> Stashed changes
        let node_id = NodeId(self.next_node_id);
        self.next_node_id += 1;

        let pos = position.unwrap_or(Vec3::ZERO);
        let rot = rotation.unwrap_or(Vec3::ZERO);
        let scl = scale.unwrap_or(Vec3::ONE);

        let mut obj = Object::new(name.into(), mesh, node_id, Some(pos), Some(rot), Some(scl));
        let mut node = BaseNode::new(node_id.clone(), name.into());

        if let Some(body_type) = body_type {
            let collider_points = scaled_mesh_vertices(&obj.mesh, scl);
            let collider_triangles = mesh_triangle_indices(&obj.mesh);
            let collider = ColliderBuilder::trimesh(collider_points, collider_triangles)
                .expect("creating triangle-mesh collider from mesh vertices");
            let rotation = Quat::from_euler(EulerRot::XYZ, rot.x, rot.y, rot.z);
            let (axis, angle) = rotation.to_axis_angle();
            let scaled_axis = axis * angle;

            let (r_body_handle, _collider_handle) = self.world.insert(
                RigidBodyBuilder::new(body_type)
                    .translation(rapier3d::math::Vec3::new(pos.x, pos.y, pos.z))
                    .rotation(rapier3d::math::AngVector::new(
                        scaled_axis.x,
                        scaled_axis.y,
                        scaled_axis.z,
                    )),
                collider,
            );
            obj.collider = Some(r_body_handle);
        }

        if let Some(parent) = parent {
            if let Some(parent_node) = self.nodes.iter_mut().find(|node| node.id.0 == parent.0) {
                node.parent = Some(parent.clone());
                if !parent_node
                    .childrens
                    .iter()
                    .any(|child| child.0 == node_id.0)
                {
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

<<<<<<< Updated upstream
    pub fn draw(&self, target: &mut Frame, indices: &NoIndices, program: &Program, params: &DrawParameters) {
=======
    pub fn update_physics(&mut self, dt: f32) {
        self.world.integration_parameters.dt = dt;
        self.world.step();

        for v in &mut self.objects {
            v.update(&mut self.world);
        }
    }

    pub fn draw(&self, target: &mut Frame, indices: &NoIndices, params: &DrawParameters, engine: &mut Engine) {
>>>>>>> Stashed changes
        for obj in self.objects.iter().clone() {
            if let Some(shape) = &obj.mesh.shape {
                let model = Mat4::from_scale_rotation_translation(
                    obj.scale,
                    Quat::from_euler(
                        EulerRot::XYZ,
                        obj.rotation.x,
                        obj.rotation.y,
                        obj.rotation.z,
                    ),
                    obj.position,
                );

<<<<<<< Updated upstream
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
=======
                engine.set_shader(None, None);
                if let Some(program) = &engine.program {
                    if Some(obj.id) != self.selected_object {
                        target.draw(shape, indices, program, &uniform! {
                            model: model.to_cols_array_2d(),
                            view: self.view,
                            perspective: self.perspective.unwrap_or(self.default_perspective),
                            u_color: obj.get_color().to_array(),
                            u_light: self.lights.first().copied().unwrap_or([0.0, 0.0, 0.0]),
                            diffuse_tex: obj.get_diffuse_texture(self).unwrap_or(&self.none_texture),
                            normal_tex: obj.material.normal_map.as_ref().map_or(&self.none_texture, |v| v),
                        }, params).unwrap();
                    } else {
                        target.draw(shape, indices, program, &uniform! {
                            model: model.to_cols_array_2d(),
                            view: self.view,
                            perspective: self.perspective.unwrap_or(self.default_perspective),
                            u_color: (obj.get_color() + Vec4::new(0.3, 0.0, 0.0, 0.8)).to_array(),
                            u_light: self.lights.first().copied().unwrap_or([0.0, 0.0, 0.0]),
                            diffuse_tex: obj.get_diffuse_texture(self).unwrap_or(&self.none_texture),
                            normal_tex: obj.material.normal_map.as_ref().map_or(&self.none_texture, |v| v),
                        }, params).unwrap();
                    }
                }
>>>>>>> Stashed changes
            }
        }
    }
}