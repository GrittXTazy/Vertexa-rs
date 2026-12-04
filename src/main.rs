#[macro_use]
extern crate glium;
extern crate image;

use vertexa::{Engine, editor::ui::Ui_Handle, platform::{device_event::parse_device_events, window_event::parse_window_events}, scene::{fly_camera::FlyCamera, scene::Scene}};

use winit::{
    event::Event,
};
use std::{time::Instant};

fn main() {
    let mut engine = Engine::new();

    engine.scene = Some(Scene::new(&engine.display));
    engine.scene.as_mut().unwrap().default_scene(&engine.display);

    let mut ui_handle = Ui_Handle::new();
    let mut camera = FlyCamera::default();

    let mut last_frame = Instant::now();

    let event_loop = engine.event_loop.take().expect("event loop already taken");
    event_loop.run(move |ev, window_target| {
        engine.imgui_platform.handle_event(engine.imgui_context.io_mut(), &engine.window, &ev);
        match ev {
            Event::NewEvents(_) => {
                let now = Instant::now();
                engine.imgui_context.io_mut().update_delta_time(now - last_frame);
                last_frame = now;
            }
            glium::winit::event::Event::WindowEvent { event, .. } => {
                parse_window_events(event, &window_target, &mut engine, &mut ui_handle, &mut camera);
            },
            glium::winit::event::Event::DeviceEvent { event, ..} => {
                parse_device_events(event, &mut camera);
            },
            glium::winit::event::Event::AboutToWait => {
                engine.imgui_platform
                    .prepare_frame(engine.imgui_context.io_mut(), &engine.window)
                    .expect("preparing ImGui frame");
                engine.window.request_redraw();
            }
            _ => (),
        }
    }).unwrap();
}