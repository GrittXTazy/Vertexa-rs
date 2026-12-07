use crate::{
    Engine,
    editor::interface::MainUi,
    platform::{device_event::parse_device_events, window_event::parse_window_events},
    scene::{fly_camera::FlyCamera, scene::Scene},
};
use rapier3d::pipeline::PhysicsWorld;
use std::time::{Duration, Instant};
use winit::{event::Event, event_loop::ActiveEventLoop};

pub struct App {
    engine: Engine,
    scene: Scene,
    camera: FlyCamera,
    editor: MainUi,

    delta_time: Duration,
    last_frame: Instant,
}

impl App {
    pub fn new() -> Self {
        let engine = Engine::new();
        let mut scene = Scene::new(&engine.display);
        scene.default_scene(&engine.display);

        let display = engine.get_display();
        let editor = MainUi::new(&display);

        Self {
            engine,
            scene,
            camera: FlyCamera::default(),
            editor,
            delta_time: Duration::default(),
            last_frame: Instant::now(),
        }
    }

    pub fn run(&mut self) {
        let event_loop = self
            .engine
            .event_loop
            .take()
            .expect("event loop already taken");

        let _ = event_loop.run(move |event, active_loop| {
            self.editor.imgui_platform.handle_event(
                self.editor.imgui_context.io_mut(),
                &self.engine.window,
                &event,
            );
            self.handle_event(event, active_loop);
        });
    }

    pub fn handle_event(&mut self, event: Event<()>, active_loop: &ActiveEventLoop) {
        match event {
            Event::DeviceEvent { event, .. } => {
                parse_device_events(event, &mut self.camera);
            }
            Event::WindowEvent { event, .. } => {
                parse_window_events(
                    event,
                    active_loop,
                    &mut self.scene,
                    &mut self.editor,
                    &mut self.camera,
                    &mut self.engine,
                );
            }
            Event::AboutToWait {} => {
                let now = Instant::now();
                self.delta_time = now
                    .saturating_duration_since(self.last_frame)
                    .min(Duration::from_millis(50));
                self.last_frame = now;
                self.editor
                    .imgui_context
                    .io_mut()
                    .update_delta_time(self.delta_time);

                for action in self.editor.take_actions() {
                    if let Err(error) = self.scene.apply_scene_action(&action) {
                        eprintln!("Failed to apply scene action: {error:?}");
                    }
                }

                self.editor
                    .imgui_platform
                    .prepare_frame(self.editor.imgui_context.io_mut(), &self.engine.window)
                    .expect("preparing ImGui frame");

                self.update();
                self.engine.window.request_redraw();
            }

            _ => {}
        }
    }

    pub fn update(&mut self) {
        let window_size = self.engine.get_window_dimensions();
        let perspective = {
            let aspect_ratio = window_size.0 as f32 / window_size.1 as f32;

            let fov: f32 = 3.141592 / 3.0;
            let zfar = 1024.0;
            let znear = 0.1;

            let f = 1.0 / (fov / 2.0).tan();

            [
                [f / aspect_ratio, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, (zfar + znear) / (zfar - znear), 1.0],
                [0.0, 0.0, -(2.0 * zfar * znear) / (zfar - znear), 0.0],
            ]
        };

        self.camera.update(self.delta_time.as_secs_f32());
        self.scene.set_view(self.camera.view_matrix());
        self.scene.set_perspective(&perspective);

        self.scene.update(self.delta_time.as_secs_f32());
    }

    pub fn render(&mut self) {
        self.engine
            .request_redraw(&self.scene, &self.camera, &mut self.editor);
    }
}
