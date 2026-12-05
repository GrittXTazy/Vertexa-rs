use glam::{EulerRot, Quat, Vec2, Vec3, Vec4};
use imgui::{MouseButton, Ui};
use uuid::Uuid;

use crate::scene::scene::Scene;

const AXIS_COLORS: [[f32; 4]; 3] = [
    [0.95, 0.22, 0.20, 1.0],
    [0.30, 0.90, 0.28, 1.0],
    [0.25, 0.55, 1.00, 1.0],
];
const GIZMO_PIXELS: f32 = 90.0;
const HIT_RADIUS: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GizmoMode {
    Translate,
    Rotate,
    Scale,
}

#[derive(Clone, Copy)]
struct Transform {
    position: Vec3,
    rotation: Vec3,
    scale: Vec3,
}

struct AxisHandle {
    index: usize,
    endpoint: Vec2,
    world_axis: Vec3,
    screen_direction: Vec2,
    world_per_pixel: f32,
}

struct ActiveDrag {
    object_id: Uuid,
    mode: GizmoMode,
    axis_index: usize,
    axis_world: Vec3,
    screen_direction: Vec2,
    world_per_pixel: f32,
    start_transform: Transform,
    start_mouse: Vec2,
    start_center: Vec2,
    start_mouse_angle: f32,
}

pub struct GizmoEditor {
    mode: GizmoMode,
    active_drag: Option<ActiveDrag>,
    grid_size: f32,
}

impl GizmoEditor {
    pub fn new() -> Self {
        Self {
            mode: GizmoMode::Translate,
            active_drag: None,
            grid_size: 1.0,
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.active_drag.is_some()
    }

    pub fn cancel_drag(&mut self) {
        self.active_drag = None;
    }

    pub fn draw_toolbar(&mut self, ui: &Ui, physics_running: bool) {
        ui.text("Transform");
        ui.same_line();
        if ui.button("Move") {
            self.mode = GizmoMode::Translate;
        }
        ui.same_line();
        if ui.button("Rotate") {
            self.mode = GizmoMode::Rotate;
        }
        ui.same_line();
        if ui.button("Scale") {
            self.mode = GizmoMode::Scale;
        }
        ui.same_line();
        if physics_running {
            ui.text_colored([1.0, 0.55, 0.3, 1.0], "Physics running - transforms locked");
        } else {
            ui.text(format!("Mode: {}", self.mode.label()));
        }

        ui.same_line();
        let mut grid_size = self.grid_size;
        if ui.input_float("GridSize", &mut grid_size).step(0.1).build() {
            if grid_size.is_finite() && grid_size > 0.0 {
                self.grid_size = grid_size;
            } else {
                ui.text_colored([1.0, 0.35, 0.3, 1.0], "GridSize must be positive");
            }
        }
    }

    pub fn draw_overlay(&mut self, ui: &Ui, scene: &mut Scene, physics_running: bool) {
        if physics_running {
            self.active_drag = None;
            return;
        }

        let Some(object_id) = scene.selected_object else {
            self.active_drag = None;
            return;
        };
        let Some(object) = scene.objects.iter().find(|object| object.id == object_id) else {
            self.active_drag = None;
            return;
        };
        if !object.visible {
            self.active_drag = None;
            return;
        }
        let transform = Transform {
            position: object.position,
            rotation: object.rotation,
            scale: object.scale,
        };

        let display_size = ui.io().display_size;
        let Some(projection) = scene.perspective else {
            self.active_drag = None;
            return;
        };
        let Some((center, depth)) =
            project_point(scene.view, projection, transform.position, display_size)
        else {
            self.active_drag = None;
            return;
        };

        let projection_scale = projection[1][1];
        if display_size[1] <= 0.0 || projection_scale <= 0.0 {
            self.active_drag = None;
            return;
        }
        let world_per_pixel = 2.0 * depth / (projection_scale * display_size[1]);
        let handle_world_length = world_per_pixel * GIZMO_PIXELS;
        let orientation = Quat::from_euler(
            EulerRot::XYZ,
            transform.rotation.x,
            transform.rotation.y,
            transform.rotation.z,
        );
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let handles: Vec<_> = axes
            .iter()
            .enumerate()
            .filter_map(|(index, local_axis)| {
                let world_axis = orientation * *local_axis;
                let endpoint = project_point(
                    scene.view,
                    projection,
                    transform.position + world_axis * handle_world_length,
                    display_size,
                )?
                .0;
                let screen_delta = endpoint - center;
                let screen_length = screen_delta.length();
                (screen_length > 12.0).then_some(AxisHandle {
                    index,
                    endpoint,
                    world_axis,
                    screen_direction: screen_delta / screen_length,
                    world_per_pixel: handle_world_length / screen_length,
                })
            })
            .collect();

        self.draw_handles(
            ui,
            scene,
            center,
            transform.position,
            handle_world_length,
            orientation,
            projection,
            &handles,
            display_size,
        );
        let view = scene.view;
        self.update_drag(
            ui,
            scene,
            center,
            orientation,
            handle_world_length,
            &handles,
            view,
            projection,
            display_size,
            object_id,
            transform,
        );
    }

    fn draw_handles(
        &self,
        ui: &Ui,
        scene: &Scene,
        center: Vec2,
        position: Vec3,
        handle_world_length: f32,
        orientation: Quat,
        projection: [[f32; 4]; 4],
        handles: &[AxisHandle],
        display_size: [f32; 2],
    ) {
        let draw_list = ui.get_background_draw_list();

        match self.mode {
            GizmoMode::Translate | GizmoMode::Scale => {
                for handle in handles {
                    let color = AXIS_COLORS[handle.index];
                    draw_list
                        .add_line(imgui_point(center), imgui_point(handle.endpoint), color)
                        .thickness(3.0)
                        .build();

                    if self.mode == GizmoMode::Translate {
                        let perpendicular =
                            Vec2::new(-handle.screen_direction.y, handle.screen_direction.x);
                        let tip = handle.endpoint;
                        let back = tip - handle.screen_direction * 11.0;
                        draw_list
                            .add_line(
                                imgui_point(tip),
                                imgui_point(back + perpendicular * 5.0),
                                color,
                            )
                            .thickness(3.0)
                            .build();
                        draw_list
                            .add_line(
                                imgui_point(tip),
                                imgui_point(back - perpendicular * 5.0),
                                color,
                            )
                            .thickness(3.0)
                            .build();
                    } else {
                        draw_list
                            .add_rect(
                                imgui_point(handle.endpoint - Vec2::splat(5.0)),
                                imgui_point(handle.endpoint + Vec2::splat(5.0)),
                                color,
                            )
                            .filled(true)
                            .build();
                    }

                    draw_list.add_text(
                        imgui_point(handle.endpoint + Vec2::new(5.0, 3.0)),
                        color,
                        ["X", "Y", "Z"][handle.index],
                    );
                }
            }
            GizmoMode::Rotate => {
                let ring_radius = handle_world_length * 0.72;
                for axis_index in 0..3 {
                    let (u, v) = ring_basis(axis_index);
                    let u = orientation * u;
                    let v = orientation * v;
                    let mut previous = None;
                    for step in 0..=48 {
                        let angle = std::f32::consts::TAU * step as f32 / 48.0;
                        let point = project_point(
                            scene.view,
                            projection,
                            position + (u * angle.cos() + v * angle.sin()) * ring_radius,
                            display_size,
                        )
                        .map(|(point, _)| point);
                        if let (Some(a), Some(b)) = (previous, point) {
                            draw_list
                                .add_line(imgui_point(a), imgui_point(b), AXIS_COLORS[axis_index])
                                .thickness(2.0)
                                .build();
                        }
                        previous = point;
                    }
                }
            }
        }

        draw_list
            .add_circle(imgui_point(center), 5.0, [1.0, 1.0, 1.0, 1.0])
            .filled(true)
            .build();
    }

    fn update_drag(
        &mut self,
        ui: &Ui,
        scene: &mut Scene,
        center: Vec2,
        orientation: Quat,
        handle_world_length: f32,
        handles: &[AxisHandle],
        view: [[f32; 4]; 4],
        projection: [[f32; 4]; 4],
        display_size: [f32; 2],
        object_id: Uuid,
        transform: Transform,
    ) {
        let mouse = Vec2::from_array(ui.io().mouse_pos);
        if ui.is_mouse_released(MouseButton::Left) {
            self.active_drag = None;
        }

        if self.active_drag.is_none()
            && ui.is_mouse_clicked(MouseButton::Left)
            && !ui.io().want_capture_mouse
        {
            self.active_drag = self.hit_test(
                mouse,
                center,
                orientation,
                handle_world_length,
                handles,
                view,
                projection,
                display_size,
                object_id,
                transform,
            );
        }

        let Some(drag) = self.active_drag.as_ref() else {
            return;
        };
        if drag.object_id != object_id || !ui.is_mouse_down(MouseButton::Left) {
            return;
        }

        let Some(object) = scene
            .objects
            .iter_mut()
            .find(|object| object.id == drag.object_id)
        else {
            self.active_drag = None;
            return;
        };

        match drag.mode {
            GizmoMode::Translate => {
                let mut delta =
                    (mouse - drag.start_mouse).dot(drag.screen_direction) * drag.world_per_pixel;
                if ui.io().key_ctrl {
                    let step = self.grid_size / if ui.io().key_shift { 2.0 } else { 1.0 };
                    delta = snap_to_grid(delta, step);
                }
                object.position = drag.start_transform.position + drag.axis_world * delta;
            }
            GizmoMode::Scale => {
                let delta =
                    (mouse - drag.start_mouse).dot(drag.screen_direction) * drag.world_per_pixel;
                let mut scale = drag.start_transform.scale;
                let value = (component(scale, drag.axis_index) + delta).max(0.001);
                set_component(&mut scale, drag.axis_index, value);
                object.scale = scale;
            }
            GizmoMode::Rotate => {
                let current_angle =
                    (mouse.y - drag.start_center.y).atan2(mouse.x - drag.start_center.x);
                let delta_angle = wrap_angle(current_angle - drag.start_mouse_angle);
                let start_rotation = Quat::from_euler(
                    EulerRot::XYZ,
                    drag.start_transform.rotation.x,
                    drag.start_transform.rotation.y,
                    drag.start_transform.rotation.z,
                );
                let next_rotation = start_rotation
                    * Quat::from_axis_angle(axis_vector(drag.axis_index), delta_angle);
                let (x, y, z) = next_rotation.to_euler(EulerRot::XYZ);
                object.rotation = Vec3::new(x, y, z);
            }
        }
    }

    fn hit_test(
        &self,
        mouse: Vec2,
        center: Vec2,
        orientation: Quat,
        handle_world_length: f32,
        handles: &[AxisHandle],
        view: [[f32; 4]; 4],
        projection: [[f32; 4]; 4],
        display_size: [f32; 2],
        object_id: Uuid,
        transform: Transform,
    ) -> Option<ActiveDrag> {
        let mut closest: Option<(usize, f32, Vec3, Vec2, f32)> = None;

        match self.mode {
            GizmoMode::Translate | GizmoMode::Scale => {
                for handle in handles {
                    let (distance, along) = distance_to_segment(mouse, center, handle.endpoint);
                    if along > 0.12 && distance < HIT_RADIUS {
                        if closest.is_none_or(|(_, best, ..)| distance < best) {
                            closest = Some((
                                handle.index,
                                distance,
                                handle.world_axis,
                                handle.screen_direction,
                                handle.world_per_pixel,
                            ));
                        }
                    }
                }
            }
            GizmoMode::Rotate => {
                let ring_radius = handle_world_length * 0.72;
                for axis_index in 0..3 {
                    let (u, v) = ring_basis(axis_index);
                    let u = orientation * u;
                    let v = orientation * v;
                    let mut previous = None;
                    for step in 0..=48 {
                        let angle = std::f32::consts::TAU * step as f32 / 48.0;
                        let point = project_point(
                            view,
                            projection,
                            transform.position + (u * angle.cos() + v * angle.sin()) * ring_radius,
                            display_size,
                        )
                        .map(|(point, _)| point);
                        if let (Some(a), Some(b)) = (previous, point) {
                            let (distance, _) = distance_to_segment(mouse, a, b);
                            if distance < HIT_RADIUS
                                && closest.is_none_or(|(_, best, ..)| distance < best)
                            {
                                let axis_world = orientation * axis_vector(axis_index);
                                closest = Some((axis_index, distance, axis_world, Vec2::ZERO, 0.0));
                            }
                        }
                        previous = point;
                    }
                }
            }
        }

        let (axis_index, _, axis_world, screen_direction, world_per_pixel) = closest?;
        Some(ActiveDrag {
            object_id,
            mode: self.mode,
            axis_index,
            axis_world,
            screen_direction,
            world_per_pixel,
            start_transform: transform,
            start_mouse: mouse,
            start_center: center,
            start_mouse_angle: (mouse.y - center.y).atan2(mouse.x - center.x),
        })
    }
}

impl GizmoMode {
    fn label(self) -> &'static str {
        match self {
            Self::Translate => "Move",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
        }
    }
}

fn project_point(
    view: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
    point: Vec3,
    display_size: [f32; 2],
) -> Option<(Vec2, f32)> {
    if display_size[0] <= 0.0 || display_size[1] <= 0.0 {
        return None;
    }

    let view_position = multiply_matrix(view, Vec4::new(point.x, point.y, point.z, 1.0));
    if view_position.z <= 0.01 {
        return None;
    }
    let clip = multiply_matrix(projection, view_position);
    if clip.w <= 0.0001 {
        return None;
    }
    let ndc = clip.truncate().truncate() / clip.w;
    Some((
        Vec2::new(
            (ndc.x + 1.0) * 0.5 * display_size[0],
            (1.0 - ndc.y) * 0.5 * display_size[1],
        ),
        view_position.z,
    ))
}

fn multiply_matrix(matrix: [[f32; 4]; 4], vector: Vec4) -> Vec4 {
    Vec4::new(
        matrix[0][0] * vector.x
            + matrix[1][0] * vector.y
            + matrix[2][0] * vector.z
            + matrix[3][0] * vector.w,
        matrix[0][1] * vector.x
            + matrix[1][1] * vector.y
            + matrix[2][1] * vector.z
            + matrix[3][1] * vector.w,
        matrix[0][2] * vector.x
            + matrix[1][2] * vector.y
            + matrix[2][2] * vector.z
            + matrix[3][2] * vector.w,
        matrix[0][3] * vector.x
            + matrix[1][3] * vector.y
            + matrix[2][3] * vector.z
            + matrix[3][3] * vector.w,
    )
}

fn axis_vector(index: usize) -> Vec3 {
    match index {
        0 => Vec3::X,
        1 => Vec3::Y,
        _ => Vec3::Z,
    }
}

fn imgui_point(point: Vec2) -> [f32; 2] {
    point.to_array()
}

fn ring_basis(axis: usize) -> (Vec3, Vec3) {
    match axis {
        0 => (Vec3::Y, Vec3::Z),
        1 => (Vec3::Z, Vec3::X),
        _ => (Vec3::X, Vec3::Y),
    }
}

fn component(vector: Vec3, index: usize) -> f32 {
    match index {
        0 => vector.x,
        1 => vector.y,
        _ => vector.z,
    }
}

fn set_component(vector: &mut Vec3, index: usize, value: f32) {
    match index {
        0 => vector.x = value,
        1 => vector.y = value,
        _ => vector.z = value,
    }
}

fn distance_to_segment(point: Vec2, start: Vec2, end: Vec2) -> (f32, f32) {
    let segment = end - start;
    let length_squared = segment.length_squared();
    if length_squared <= f32::EPSILON {
        return (point.distance(start), 0.0);
    }
    let along = ((point - start).dot(segment) / length_squared).clamp(0.0, 1.0);
    (point.distance(start + segment * along), along)
}

fn wrap_angle(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

fn snap_to_grid(value: f32, step: f32) -> f32 {
    (value / step).round() * step
}

#[cfg(test)]
mod tests {
    use super::snap_to_grid;

    #[test]
    fn grid_snapping_uses_full_and_half_steps() {
        assert_eq!(snap_to_grid(0.76, 1.0), 1.0);
        assert_eq!(snap_to_grid(0.26, 0.5), 0.5);
        assert_eq!(snap_to_grid(-0.76, 1.0), -1.0);
    }
}
