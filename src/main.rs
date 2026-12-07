#[macro_use]
extern crate glium;
extern crate image;

<<<<<<< Updated upstream
mod math;
mod platform;
mod scene;
mod editor;
mod renderer;

use crate::{editor::explorer::Explorer, platform::{device_event::parse_device_events, window_event::parse_window_events}, scene::{fly_camera::FlyCamera, scene::Scene},};
use std::time::Instant;

fn main() {
    let event_loop = glium::winit::event_loop::EventLoop::builder().build().expect("event loop building");
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new().with_title("Vertexa Engine").with_inner_size(1280, 720).build(&event_loop);

    let mut egui_ctx: egui_glium::EguiGlium = egui_glium::EguiGlium::new(egui_glium::egui_winit::egui::ViewportId::ROOT, &display, &window, &event_loop);

    let image = image::load(std::io::Cursor::new(&include_bytes!("../test/test_image.jpg")), image::ImageFormat::Jpeg).unwrap().to_rgba8();
    let image_dimensions = image.dimensions();
    let diffuse_image = glium::texture::RawImage2d::from_raw_rgba_reversed(&image.into_raw(), image_dimensions);
    let diffuse_texture = glium::texture::Texture2d::new(&display, diffuse_image).unwrap();

    let mut scene = Scene::new(&display);
    scene.default_scene(&display);
    let mut explorer = Explorer::new();
    let mut camera = FlyCamera::default();

    let mut last_frame = Instant::now().elapsed().as_secs_f32();
    event_loop
        .run(move |ev, window_target| {
            match ev {
                glium::winit::event::Event::WindowEvent { event, .. } => {
                    parse_window_events(event, &window_target, &window, &mut egui_ctx, &display, &mut explorer, &mut scene, &mut camera, &mut last_frame);
                },
                glium::winit::event::Event::DeviceEvent { event, ..} => {
                    parse_device_events(event, &mut camera);
                },
                glium::winit::event::Event::AboutToWait => {
                    window.request_redraw();
                }
                _ => (),
            }
            

<<<<<<< Updated upstream
        })
        .unwrap();
}
=======
    let event_loop = engine.event_loop.take().expect("event loop already taken");
    event_loop.run(move |ev, window_target| {
        engine.imgui_platform.handle_event(engine.imgui_context.io_mut(), &engine.window, &ev);
   
        match ev {
            Event::NewEvents(_) => {
                let now = Instant::now();
                let frame_time = now - last_frame;
                last_frame = now;

                engine.imgui_context.io_mut().update_delta_time(frame_time);

                if let Some(scene) = engine.scene.as_mut() {
                    ui_handle.physics.update(scene, frame_time);
                }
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
            },
            _ => (),
        }
    }).unwrap();
}
>>>>>>> Stashed changes
=======
use vertexa::platform::app::App;

fn main() {
    let mut app = App::new();
    app.run();
}
>>>>>>> Stashed changes
