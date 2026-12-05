use std::time::Duration;

use glam::{EulerRot, Quat, Vec3};
use imgui::Ui;
use rapier3d::dynamics::RigidBodyHandle;
use uuid::Uuid;

use crate::scene::scene::Scene;

struct TransformSnapshot {
    object_id: Uuid,
    body_handle: Option<RigidBodyHandle>,
    position: Vec3,
    rotation: Vec3,
    scale: Vec3,
}

pub struct PhysicsUi {
    running: bool,
    initial_transforms: Vec<TransformSnapshot>,
    elapsed_seconds: f32,
    step_count: u64,
    last_step_seconds: f32,
}

impl PhysicsUi {
    pub fn new() -> Self {
        Self {
            running: false,
            initial_transforms: Vec::new(),
            elapsed_seconds: 0.0,
            step_count: 0,
            last_step_seconds: 0.0,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn update(&mut self, scene: &mut Scene, delta_time: Duration) {
        if !self.running {
            return;
        }

        let dt = delta_time.as_secs_f32();
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }

        let dt = dt.min(0.1);
        scene.update_physics(dt);
        self.elapsed_seconds += dt;
        self.step_count += 1;
        self.last_step_seconds = dt;
    }

    pub fn draw_content(&mut self, ui: &Ui, scene: &mut Scene) {
        let mut start_requested = false;
        let mut stop_requested = false;

        if self.running {
            stop_requested = ui.button("Stop and reset");
        } else {
            start_requested = ui.button("Start simulation");
        }

        ui.separator();
        ui.text(format!(
            "State: {}",
            if self.running { "Running" } else { "Stopped" }
        ));
        ui.text(format!("Simulation time: {:.2} s", self.elapsed_seconds));
        ui.text(format!("Physics steps: {}", self.step_count));
        ui.text(format!(
            "Last step: {:.3} ms",
            self.last_step_seconds * 1000.0
        ));
        ui.separator();
        ui.text(format!("Rigid bodies: {}", scene.world.bodies.len()));
        ui.text(format!("Colliders: {}", scene.world.colliders.len()));
        ui.text(format!(
            "Objects with physics: {}",
            scene
                .objects
                .iter()
                .filter(|object| object.collider.is_some())
                .count()
        ));
        ui.text(format!(
            "Gravity: ({:.2}, {:.2}, {:.2})",
            scene.world.gravity.x, scene.world.gravity.y, scene.world.gravity.z
        ));
        ui.text(format!(
            "Configured timestep: {:.3} ms",
            scene.world.integration_parameters.dt * 1000.0
        ));

        if start_requested {
            self.start(scene);
        } else if stop_requested {
            self.stop(scene);
        }
    }

    fn start(&mut self, scene: &mut Scene) {
        self.initial_transforms = scene
            .objects
            .iter()
            .map(|object| TransformSnapshot {
                object_id: object.id,
                body_handle: object.collider,
                position: object.position,
                rotation: object.rotation,
                scale: object.scale,
            })
            .collect();

        for state in &self.initial_transforms {
            if let Some(body_handle) = state.body_handle {
                set_body_transform(scene, body_handle, state.position, state.rotation);
            }
        }

        self.elapsed_seconds = 0.0;
        self.step_count = 0;
        self.last_step_seconds = 0.0;
        self.running = true;
    }

    fn stop(&mut self, scene: &mut Scene) {
        self.running = false;

        for state in &self.initial_transforms {
            if let Some(object) = scene
                .objects
                .iter_mut()
                .find(|object| object.id == state.object_id)
            {
                object.position = state.position;
                object.rotation = state.rotation;
                object.scale = state.scale;
            }
        }

        for state in &self.initial_transforms {
            if let Some(body_handle) = state.body_handle {
                set_body_transform(scene, body_handle, state.position, state.rotation);
            }
        }
    }
}

fn set_body_transform(
    scene: &mut Scene,
    body_handle: RigidBodyHandle,
    position: Vec3,
    rotation: Vec3,
) {
    let visual_rotation = Quat::from_euler(EulerRot::XYZ, rotation.x, rotation.y, rotation.z);
    let (axis, angle) = visual_rotation.to_axis_angle();
    let rapier_rotation = rapier3d::math::rotation_from_angle(rapier3d::math::AngVector::new(
        axis.x * angle,
        axis.y * angle,
        axis.z * angle,
    ));

    if let Some(body) = scene.world.bodies.get_mut(body_handle) {
        body.set_translation(
            rapier3d::math::Vector::new(position.x, position.y, position.z),
            true,
        );
        body.set_rotation(rapier_rotation, true);
        body.set_linvel(rapier3d::math::Vector::ZERO, true);
        body.set_angvel(rapier3d::math::AngVector::ZERO, true);
        body.reset_forces(true);
        body.reset_torques(true);
    }
}
