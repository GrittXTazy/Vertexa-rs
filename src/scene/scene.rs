<<<<<<< Updated upstream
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
=======
use std::{char::MAX, collections::HashSet};

use crate::{
    editor::node::{BaseNode, NodeId},
    scene::{
        light::{PointLight, SunLight},
>>>>>>> Stashed changes
        mesh::Mesh,
        object::{Object, create_none_texture},
    },
};
<<<<<<< Updated upstream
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
=======
use glam::{Vec3, Vec4};
use glium::{Display, Texture2d, glutin::surface::WindowSurface};
use rapier3d::prelude::*;
use uuid::Uuid;

const MAX_DEPTH: u8 = 8;
const PHYSICS_STEP: f32 = 1.0 / 120.0;
const MAX_PHYSICS_FRAME_TIME: f32 = 0.05;
const MAX_PHYSICS_SUBSTEPS: u32 = 2;

#[derive(Debug)]
pub enum SceneAction {
    SelectObejct(Uuid),
    DeleteOnject(Uuid),
    ReparentObject { from: Uuid, to: Option<Uuid> },
    TransformObject(Uuid, [[f32; 3]; 3]),
    SetObjectPosition(Uuid, [f32; 3]),
    SetObjectRotation(Uuid, [f32; 3]),

    SetObjectRotationX(Uuid, f32),
    SetObjectRotationY(Uuid, f32),
    SetObjectRotationZ(Uuid, f32),

    SetObjectScale(Uuid, [f32; 3]),
    ChangeObjectColor(Uuid, [f32; 4]),
    SetVisible(Uuid, bool),

    SunSetDirectionX(f32),
    SunSetDirectionY(f32),
    SunSetDirectionZ(f32),
    SunSetColor(Vec3),
    SunSetIntensity(f32),

}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReparentError {
    ChildNotFound,
    ParentNotFound,
    WouldCreateCycle,
}

#[derive(Debug)]
pub enum SceneActionError {
    ObjectNotFound(Uuid),
    Reparent(ReparentError),
}

pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<PointLight>,
    pub sun: SunLight,
    pub actions: Vec<SceneAction>,
>>>>>>> Stashed changes
    pub selected_object: Option<Uuid>,
>>>>>>> Stashed changes

    pub world: PhysicsWorld,
    physics_accumulator: f32,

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
<<<<<<< Updated upstream
=======
            world: PhysicsWorld::new(),
=======
            sun: SunLight::default(),
            actions: Vec::new(),
>>>>>>> Stashed changes
            selected_object: None,
>>>>>>> Stashed changes

            world: PhysicsWorld::new(),
            physics_accumulator: 0.0,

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
<<<<<<< Updated upstream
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
=======
        let cube_mesh = Mesh::cube_with_buffer(display).expect("creating cube mesh");

        for i in 0..2000 {
            self.new_object(
                "Cube",
                cube_mesh.clone(),
                RigidBodyType::Dynamic, 
                None, 
                Some(Vec3::new(0.0, i as f32 + 1.2, 0.0)), 
                Some(Vec3::new(0.0, 0.0, 0.0)),
                None
            );
        }

        self.new_object(
            "Floor",
            cube_mesh.clone(),
            RigidBodyType::Fixed,
            None,
            Some(Vec3::new(82.0, -2.0, 0.0)),
            Some(Vec3::new(0.0, 0.0, 1.0)),
            Some(Vec3::new(80.0, 1.0, 80.0))
        );

        self.new_object(
            "Floor",
            cube_mesh.clone(),
            RigidBodyType::Fixed,
            None,
            Some(Vec3::new(-82.0, -2.0, 0.0)),
            Some(Vec3::new(0.0, 0.0, -1.0)),
            Some(Vec3::new(80.0, 1.0, 80.0))
        );
    }

    pub fn update(&mut self, dt: f32) {
        self.physics_accumulator = (self.physics_accumulator + dt.clamp(0.0, MAX_PHYSICS_FRAME_TIME)).min(PHYSICS_STEP * 3.0);
        self.world.integration_parameters.dt = PHYSICS_STEP;
        let mut substeps = 0;
        while self.physics_accumulator >= PHYSICS_STEP && substeps < MAX_PHYSICS_SUBSTEPS {
            self.world.step();
            self.physics_accumulator -= PHYSICS_STEP;
            substeps += 1;
        }

        for obj in &mut self.objects {
            if !self.world.bodies[obj.rigidbody_handle].is_fixed() {
                obj.update(dt, &self.world);
            }
        }
>>>>>>> Stashed changes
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

    // -- By Id -- //
    pub fn get_object_by_id(&mut self, id: &Uuid) -> Result<&Object, SceneActionError> {
        self.objects.iter().find(|o| o.id == *id).ok_or_else(|| SceneActionError::ObjectNotFound(id.clone()))
    }

    pub fn get_object_by_id_mut(&mut self, id: &Uuid) -> Result<&mut Object, SceneActionError> {
        self.objects.iter_mut().find(|o| o.id == *id).ok_or_else(|| SceneActionError::ObjectNotFound(id.clone()))
    }

    pub fn get_selected_object(&self) -> Option<&Object> {
        let Some(id) = self.selected_object else {
            return None;
        };
        self.objects.iter().find(|object| object.id == id)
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

<<<<<<< Updated upstream
    pub fn new_object(&mut self, name: &str, mesh: Mesh, parent: Option<NodeId>, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>, body_type: Option<RigidBodyType>) -> &Object {
>>>>>>> Stashed changes
        let node_id = NodeId(self.next_node_id);
        self.next_node_id += 1;

        let pos = position.unwrap_or(Vec3::ZERO);
        let rot = rotation.unwrap_or(Vec3::ZERO);
        let scl = scale.unwrap_or(Vec3::ONE);

        let mut obj = Object::new(name.into(), mesh, node_id, Some(pos), Some(rot), Some(scl));
=======
    fn create_collider_from_mesh(
        mesh: &Mesh,
        scale: Vec3,
        body_type: RigidBodyType,
    ) -> Collider {
        let vertices: Vec<rapier3d::math::Vector> = mesh.vertices
            .iter()
            .map(|vertex| {
                rapier3d::math::Vector::new(
                    vertex.position[0] * scale.x,
                    vertex.position[1] * scale.y,
                    vertex.position[2] * scale.z,
                )
            })
            .collect();

        let builder = if body_type == RigidBodyType::Dynamic {
            ColliderBuilder::convex_hull(&vertices)
                .expect("Dynamic bodies need a valid convex collider")
        } else {
            let indices: Vec<[u32; 3]> = (0..vertices.len() as u32)
                .collect::<Vec<_>>()
                .chunks_exact(3)
                .map(|triangle| [triangle[0], triangle[1], triangle[2]])
                .collect();
            ColliderBuilder::trimesh_with_flags(
                vertices,
                indices,
                TriMeshFlags::FIX_INTERNAL_EDGES,
            )
            .expect("Static mesh collider could not be built")
        };

        builder.build()
    }

    fn build_rigid_body(&mut self, body_type: RigidBodyType, position: Vec3, rotation: Vec3) -> RigidBodyHandle {
        let builder = match body_type {
            RigidBodyType::Dynamic => RigidBodyBuilder::dynamic(),
            RigidBodyType::Fixed => RigidBodyBuilder::fixed(),
            RigidBodyType::KinematicPositionBased => RigidBodyBuilder::kinematic_position_based(),
            RigidBodyType::KinematicVelocityBased => RigidBodyBuilder::kinematic_velocity_based(),
            RigidBodyType::SoftFrame => todo!(),
        }
        .translation(rapier3d::math::Vector::new(position.x, position.y, position.z));

        let handle = self.world.insert_body(builder);
        let rotation = glam::Quat::from_euler(
            glam::EulerRot::XYZ, rotation.x, rotation.y, rotation.z,
        );
        self.world.bodies[handle].set_rotation(
            rapier3d::glamx::Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
            true,
        );
        handle
    }

    pub fn new_object(&mut self, name: &str, mesh: Mesh, body_type: RigidBodyType, parent: Option<NodeId>, position: Option<Vec3>, rotation: Option<Vec3>, scale: Option<Vec3>) -> &Object {
        let node_id = NodeId(self.next_node_id);
        self.next_node_id += 1;

        let position = position.unwrap_or(Vec3::ZERO);
        let rotation= rotation.unwrap_or(Vec3::ZERO);
        let scale = scale.unwrap_or(Vec3::ONE);

        let rigidbody_handle = self.build_rigid_body(body_type, position, rotation);
        let collider = Self::create_collider_from_mesh(&mesh, scale, body_type);
        let collider_handle = self.world.insert_collider(collider, Some(rigidbody_handle));

        let obj = Object::new(
            name.into(),
            mesh,
            collider_handle,
            rigidbody_handle,
            node_id.clone(),
            Some(position),
            Some(rotation),
            Some(scale),
        );
>>>>>>> Stashed changes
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
        self.new_colored_light(Vec3::from_array(position), Vec3::ONE, 20.0, 0.15);
    }

<<<<<<< Updated upstream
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
=======
    pub fn new_colored_light(&mut self, position: Vec3, color: Vec3, intensity: f32, radius: f32) {
        self.lights
            .push(PointLight::new(position, color, intensity.max(0.0), radius));
    }

    // --- Nodes --- //

    pub fn reparent_node(&mut self, child_id: NodeId, parent_id: Option<NodeId>) -> Result<(), ReparentError> {
        let Some(child_index) = self.nodes.iter().position(|node| node.id.0 == child_id.0) else {
            return Err(ReparentError::ChildNotFound);
        };

        let parent_index = if let Some(parent_id) = parent_id.as_ref() {
            let Some(index) = self.nodes.iter().position(|node| node.id.0 == parent_id.0) else {
                return Err(ReparentError::ParentNotFound);
            };
            Some(index)
        } else {
            None
        };

        if parent_index == Some(child_index) {
            return Err(ReparentError::WouldCreateCycle);
        }

        if let Some(parent_id) = parent_id.as_ref() {
            let mut pending = vec![child_id.0];
            let mut visited = HashSet::new();

            while let Some(current_id) = pending.pop() {
                if current_id == parent_id.0 {
                    return Err(ReparentError::WouldCreateCycle);
                }
                if !visited.insert(current_id) {
                    continue;
                }
                if let Some(node) = self.nodes.iter().find(|node| node.id.0 == current_id) {
                    pending.extend(node.childrens.iter().map(|child| child.0));
>>>>>>> Stashed changes
                }
>>>>>>> Stashed changes
            }
        }

        for node in &mut self.nodes {
            node.childrens.retain(|id| id.0 != child_id.0);
        }

        self.nodes[child_index].parent = parent_id.clone();
        if let Some(parent_index) = parent_index {
            self.nodes[parent_index].childrens.push(child_id);
        }

        Ok(())
    }

    // --- Actions --- //
    fn update_rotation(&mut self, id: &Uuid, f: impl FnOnce(&mut Vec3)) -> Result<(), SceneActionError> {
        let (rot, handle) = {
            let obj = self.get_object_by_id_mut(id)?;
            f(&mut obj.rotation);
            (obj.rotation, obj.rigidbody_handle)
        };
        let q = glam::Quat::from_euler(glam::EulerRot::XYZ, rot.x, rot.y, rot.z);
        self.world.bodies[handle].set_rotation(
            rapier3d::glamx::Quat::from_xyzw(q.x, q.y, q.z, q.w),
            true,
        );
        Ok(())
    }


    fn update_position(&mut self, id: &Uuid, f: impl FnOnce(&mut Vec3)) -> Result<(), SceneActionError> {
        let (pos, handle) = {
            let obj = self.get_object_by_id_mut(id)?;
            f(&mut obj.position);
            (obj.position, obj.rigidbody_handle)
        };
        self.world.bodies[handle].set_translation(
            rapier3d::math::Vector::new(pos.x, pos.y, pos.z),
            true,
        );
        Ok(())
    }

    pub fn add_action(&mut self, action: SceneAction) {
        self.actions.push(action);
    }

    pub fn apply_scene_action(
        &mut self,
        action: &SceneAction,
    ) -> Result<(), SceneActionError> {
        use SceneAction::*;

        match action {
            SelectObejct(id) => {
                self.get_object_by_id(id)?;
                self.selected_object = Some(id.clone());
            }
            DeleteOnject(_) => {}

            ReparentObject { from, to } => {
                let child_node = self.get_object_by_id(from)?.node_id.clone();
                let parent_node = to
                    .as_ref()
                    .map(|pid| self.get_object_by_id(pid).map(|o| o.node_id.clone()))
                    .transpose()?;
                self.reparent_node(child_node, parent_node)
                    .map_err(SceneActionError::Reparent)?;
            }

            TransformObject(id, t) => {
                self.get_object_by_id_mut(id)?
                    .mesh
                    .set_transformation(t[0], t[1], t[2]);
            }

            SetObjectPosition(id, p) => {
                self.update_position(id, |pos| *pos = Vec3::from_array(*p))?;
            }

            SetObjectRotation(id, r) => {
                self.update_rotation(id, |rot| *rot = Vec3::from_array(*r))?;
            }

            SetObjectRotationX(id, x) => {
                self.update_rotation(id, |rot| rot.x = *x)?;
            }
            SetObjectRotationY(id, y) => {
                self.update_rotation(id, |rot| rot.y = *y)?;
            }
            SetObjectRotationZ(id, z) => {
                self.update_rotation(id, |rot| rot.z = *z)?;
            }

            SetObjectScale(id, scale) => {
                let scale = Vec3::from_array(*scale);
                let (mesh, collider_handle, body_handle) = {
                    let obj = self.get_object_by_id_mut(id)?;
                    obj.scale = scale;
                    (obj.mesh.clone(), obj.collider_handle, obj.rigidbody_handle)
                };
                let body_type = self.world.bodies[body_handle].body_type();
                let shape = Self::create_collider_from_mesh(&mesh, scale, body_type);
                self.world.colliders[collider_handle]
                    .set_shape(shape.shared_shape().clone());
            }

            SetVisible(id, visible) => {
                self.get_object_by_id_mut(id)?.set_visible(*visible);
            }

            ChangeObjectColor(id, color) => {
                self.get_object_by_id_mut(id)?.color = Vec4::from_array(*color);
            }

            SunSetDirectionX(x) => self.sun.direction.x = *x,
            SunSetDirectionY(y) => self.sun.direction.y = *y,
            SunSetDirectionZ(z) => self.sun.direction.z = *z,
            SunSetColor(color) => self.sun.color = *color,
            SunSetIntensity(intensity) => self.sun.intensity = *intensity,
        }

        Ok(())
    }
<<<<<<< Updated upstream
}
=======
}

>>>>>>> Stashed changes
