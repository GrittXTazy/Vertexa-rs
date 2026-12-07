<<<<<<< Updated upstream
use egui_glium::egui_winit::egui::Context;
use glium::{Display, Frame, glutin::surface::WindowSurface, winit::{self, event_loop::ActiveEventLoop, window::CursorGrabMode}};
use crate::{editor::explorer::Explorer, renderer::render::global_draw, scene::{fly_camera::{FlyCamera, stop_cursor_look}, scene::Scene}};

pub fn parse_window_events(event: glium::winit::event::WindowEvent, target_window: &ActiveEventLoop, window: &winit::window::Window, egui_ctx: &mut egui_glium::EguiGlium, display: &Display<WindowSurface>, explorer: &mut Explorer, scene: &mut Scene, camera: &mut FlyCamera, last_frame: &mut f32) {
=======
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
>>>>>>> Stashed changes
    let mut cursor_position = None;
    let mut look_start_position = None;

    egui_ctx.on_event(window, &event);

    match event {
        glium::winit::event::WindowEvent::CloseRequested => {
            target_window.exit();
        }

        glium::winit::event::WindowEvent::RedrawRequested => {
<<<<<<< Updated upstream
<<<<<<< Updated upstream
            let mut target: Frame = display.draw();
                
                global_draw(display, window, &mut target, egui_ctx, explorer, camera, scene, last_frame);
            
            target.finish().unwrap();
=======
            ui_handle.record_frame();
            engine.target_frame = Some(engine.display.draw());
            if engine.target_frame.is_some() {
                global_draw(engine, ui_handle, camera);
                if let Some(frame) = engine.target_frame.take() {
                    frame.finish().unwrap();
                }
            }
>>>>>>> Stashed changes
        },
=======
            engine.request_redraw(scene, camera, editor);
        }
>>>>>>> Stashed changes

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
<<<<<<< Updated upstream
                window
=======
                engine
                    .window
>>>>>>> Stashed changes
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .expect("locking cursor for camera look");
                window.set_cursor_visible(false);
            } else if was_looking && !camera.is_looking() {
<<<<<<< Updated upstream
                stop_cursor_look(&window, &mut cursor_position, &mut look_start_position);
=======
                stop_cursor_look(
                    &engine.window,
                    &mut cursor_position,
                    &mut look_start_position,
                );
>>>>>>> Stashed changes
            }
        }

        glium::winit::event::WindowEvent::Resized(window_size) => {
<<<<<<< Updated upstream
            display.resize(window_size.into());
        },
=======
            engine.display.resize(window_size.into());
        }
>>>>>>> Stashed changes

        glium::winit::event::WindowEvent::Focused(false) => {
            let was_looking = camera.is_looking();
            camera.clear_pressed_keys();
            if was_looking {
<<<<<<< Updated upstream
                stop_cursor_look(&window, &mut cursor_position, &mut look_start_position);
=======
                stop_cursor_look(
                    &engine.window,
                    &mut cursor_position,
                    &mut look_start_position,
                );
>>>>>>> Stashed changes
            }
        }

        _ => (),
    }
}
