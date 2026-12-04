use glium::{Frame, winit::{self, event_loop::ActiveEventLoop, window::CursorGrabMode}};
use crate::{Engine, editor::ui::Ui_Handle, renderer::render::global_draw, scene::fly_camera::{FlyCamera, stop_cursor_look}};

pub fn parse_window_events(event: glium::winit::event::WindowEvent, target_window: &ActiveEventLoop, engine: &mut Engine, ui_handle: &mut Ui_Handle, camera: &mut FlyCamera) {
    let mut cursor_position = None;
    let mut look_start_position = None;

    match event {
        glium::winit::event::WindowEvent::CloseRequested => {
            target_window.exit();
        },

        glium::winit::event::WindowEvent::RedrawRequested => {
            engine.target_frame = Some(engine.display.draw());
            if engine.target_frame.is_some() {
                global_draw(engine, ui_handle, camera);
                if let Some(frame) = engine.target_frame.take() {
                    frame.finish().unwrap();
                }
            }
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
                engine.window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .expect("locking cursor for camera look");
                engine.window.set_cursor_visible(false);
            } else if was_looking && !camera.is_looking() {
                stop_cursor_look(&engine.window, &mut cursor_position, &mut look_start_position);
            }
        },

        glium::winit::event::WindowEvent::Resized(window_size) => {
            engine.display.resize(window_size.into());
        },

        glium::winit::event::WindowEvent::Focused(false) => {
            let was_looking = camera.is_looking();
            camera.clear_pressed_keys();
            if was_looking {
                stop_cursor_look(&engine.window, &mut cursor_position, &mut look_start_position);
            }
        },

        _ => (),
    }
}