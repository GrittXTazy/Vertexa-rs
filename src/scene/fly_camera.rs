use std::collections::HashSet;

use glam::Vec3;
use glium::winit::{event::{ElementState, KeyEvent},keyboard::{KeyCode, PhysicalKey}};
use glium::winit::{dpi::PhysicalPosition, window::{CursorGrabMode, Window}};

const BASE_SPEED: f32 = 5.0;
const SHIFT_MULTIPLIER: f32 = 3.0;
const MOUSE_SENSITIVITY: f32 = 0.0025;

pub fn stop_cursor_look(window: &Window, cursor_position: &mut Option<PhysicalPosition<f64>>, look_start_position: &mut Option<PhysicalPosition<f64>>) {
    let restore_result = look_start_position
        .take()
        .map(|position| {
            *cursor_position = Some(position);
            window.set_cursor_position(position)
        })
        .transpose();
    let release_result = window.set_cursor_grab(CursorGrabMode::None);
    window.set_cursor_visible(true);

    restore_result.expect("restoring cursor position after camera look");
    release_result.expect("releasing cursor grab after camera look");
}

pub struct FlyCamera {
    position: Vec3,
    yaw: f32,
    pitch: f32,
    pressed_keys: HashSet<KeyCode>,
}

impl Default for FlyCamera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 5.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: (-2.0_f32).atan2(5.0),
            pressed_keys: HashSet::new(),
        }
    }
}

impl FlyCamera {
    pub fn is_looking(&self) -> bool {
        self.pressed_keys.contains(&KeyCode::KeyZ)
    }

    pub fn handle_keyboard_input(&mut self, event: &KeyEvent) {
        let PhysicalKey::Code(key) = event.physical_key else {
            return;
        };

        match event.state {
            ElementState::Pressed => {
                self.pressed_keys.insert(key);
            }
            ElementState::Released => {
                self.pressed_keys.remove(&key);
            }
        }
    }

    pub fn clear_pressed_keys(&mut self) {
        self.pressed_keys.clear();
    }

    pub fn handle_mouse_motion(&mut self, delta: (f64, f64)) {
        if !self.pressed_keys.contains(&KeyCode::KeyZ) {
            return;
        }

        self.yaw += delta.0 as f32 * MOUSE_SENSITIVITY;
        self.pitch = (self.pitch - delta.1 as f32 * MOUSE_SENSITIVITY).clamp(
            -std::f32::consts::FRAC_PI_2 + 0.01,
            std::f32::consts::FRAC_PI_2 - 0.01,
        );
    }

    pub fn update(&mut self, dt: f32) {
        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize();
        let mut movement = Vec3::ZERO;

        if self.pressed_keys.contains(&KeyCode::KeyW) {
            movement += forward;
        }
        if self.pressed_keys.contains(&KeyCode::KeyS) {
            movement -= forward;
        }
        if self.pressed_keys.contains(&KeyCode::KeyD) {
            movement += right;
        }
        if self.pressed_keys.contains(&KeyCode::KeyA) {
            movement -= right;
        }
        if self.pressed_keys.contains(&KeyCode::KeyQ) {
            movement += Vec3::Y;
        }
        if self.pressed_keys.contains(&KeyCode::KeyE) {
            movement -= Vec3::Y;
        }

        if movement != Vec3::ZERO {
            let speed = if self.pressed_keys.contains(&KeyCode::ShiftLeft)
                || self.pressed_keys.contains(&KeyCode::ShiftRight)
            {
                BASE_SPEED * SHIFT_MULTIPLIER
            } else {
                BASE_SPEED
            };
            self.position += movement.normalize() * speed * dt;
        }
    }

    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);

        [
            [right.x, up.x, forward.x, 0.0],
            [right.y, up.y, forward.y, 0.0],
            [right.z, up.z, forward.z, 0.0],
            [
                -self.position.dot(right),
                -self.position.dot(up),
                -self.position.dot(forward),
                1.0,
            ],
        ]
    }

    fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_is_applied_in_camera_space() {
        let mut camera = FlyCamera::default();
        camera.pressed_keys.insert(KeyCode::KeyW);
        let initial_view = camera.view_matrix();

        camera.update(1.0);

        assert_ne!(camera.view_matrix(), initial_view);
    }

    #[test]
    fn vertical_keys_move_in_opposite_directions() {
        let mut camera = FlyCamera::default();
        let initial_view = camera.view_matrix();

        camera.pressed_keys.insert(KeyCode::KeyQ);
        camera.update(1.0);
        let moved_up = camera.view_matrix();

        camera.pressed_keys.clear();
        camera.pressed_keys.insert(KeyCode::KeyE);
        camera.update(1.0);

        assert_eq!(camera.view_matrix(), initial_view);
        assert_ne!(moved_up, initial_view);
    }

    #[test]
    fn mouse_look_only_works_while_z_is_held() {
        let mut camera = FlyCamera::default();
        let initial_view = camera.view_matrix();

        camera.handle_mouse_motion((100.0, 0.0));
        assert_eq!(camera.view_matrix(), initial_view);

        camera.pressed_keys.insert(KeyCode::KeyZ);
        camera.handle_mouse_motion((100.0, 0.0));
        assert_ne!(camera.view_matrix(), initial_view);
    }
}
