use crate::{
    Engine,
    editor::interface::MainUi,
    scene::{
        fly_camera::{FlyCamera, stop_cursor_look},
        scene::Scene,
    },
};
use glium::{
    Frame,
    winit::{event_loop::ActiveEventLoop, window::CursorGrabMode},
};

pub fn parse_window_events(
    event: glium::winit::event::WindowEvent,
    target_window: &ActiveEventLoop,
    scene: &mut Scene,
    editor: &mut MainUi,
    camera: &mut FlyCamera,
    engine: &mut Engine,
) {
    let mut cursor_position = None;
    let mut look_start_position = None;

    // egui_ctx.on_event(window, &event);

    match event {
        glium::winit::event::WindowEvent::CloseRequested => {
            target_window.exit();
        }

        glium::winit::event::WindowEvent::RedrawRequested => {
            engine.request_redraw(scene, camera, editor);
        },

        glium::winit::event::WindowEvent::CursorMoved { position, .. } => {
            if !camera.is_looking() {
                cursor_position = Some(position);
            }
        }

        glium::winit::event::WindowEvent::KeyboardInput { event, .. } => {
            let was_looking = camera.is_looking();
            camera.handle_keyboard_input(&event);
            if !was_looking && camera.is_looking() {
                look_start_position = cursor_position;
                engine
                    .window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .expect("locking cursor for camera look");
                engine.window.set_cursor_visible(false);
            } else if was_looking && !camera.is_looking() {
                stop_cursor_look(
                    &engine.window,
                    &mut cursor_position,
                    &mut look_start_position,
                );
            }
        }

        glium::winit::event::WindowEvent::Resized(window_size) => {
            engine.display.resize(window_size.into());
        }

        glium::winit::event::WindowEvent::Focused(false) => {
            let was_looking = camera.is_looking();
            camera.clear_pressed_keys();
            if was_looking {
                stop_cursor_look(
                    &engine.window,
                    &mut cursor_position,
                    &mut look_start_position,
                );
            }
        }

        _ => (),
    }
}