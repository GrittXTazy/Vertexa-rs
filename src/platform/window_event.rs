use egui_glium::egui_winit::egui::Context;
use glium::{Display, Frame, glutin::surface::WindowSurface, winit::{self, event_loop::ActiveEventLoop, window::CursorGrabMode}};
use crate::{editor::explorer::Explorer, renderer::render::global_draw, scene::{fly_camera::{FlyCamera, stop_cursor_look}, scene::Scene}};

pub fn parse_window_events(event: glium::winit::event::WindowEvent, target_window: &ActiveEventLoop, window: &winit::window::Window, egui_ctx: &mut egui_glium::EguiGlium, display: &Display<WindowSurface>, explorer: &mut Explorer, scene: &mut Scene, camera: &mut FlyCamera, last_frame: &mut f32) {
    let mut cursor_position = None;
    let mut look_start_position = None;

    egui_ctx.on_event(window, &event);

    match event {
        glium::winit::event::WindowEvent::CloseRequested => {
            target_window.exit();
        },

        glium::winit::event::WindowEvent::RedrawRequested => {
            let mut target: Frame = display.draw();
                
                global_draw(display, window, &mut target, egui_ctx, explorer, camera, scene, last_frame);
            
            target.finish().unwrap();
        },

        glium::winit::event::WindowEvent::CursorMoved { position, .. } => {
            if !camera.is_looking() {
                cursor_position = Some(position);
            }
        },

        glium::winit::event::WindowEvent::KeyboardInput { event, .. } => {
            let was_looking = camera.is_looking();
            camera.handle_keyboard_input(&event);
            if !was_looking && camera.is_looking() {
                look_start_position = cursor_position;
                window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .expect("locking cursor for camera look");
                window.set_cursor_visible(false);
            } else if was_looking && !camera.is_looking() {
                stop_cursor_look(&window, &mut cursor_position, &mut look_start_position);
            }
        },

        glium::winit::event::WindowEvent::Resized(window_size) => {
            display.resize(window_size.into());
        },

        glium::winit::event::WindowEvent::Focused(false) => {
            let was_looking = camera.is_looking();
            camera.clear_pressed_keys();
            if was_looking {
                stop_cursor_look(&window, &mut cursor_position, &mut look_start_position);
            }
        },

        _ => (),
    }
}