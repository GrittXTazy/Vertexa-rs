use std::{collections::HashMap, num::NonZeroU32};

pub mod editor;
pub mod math;
pub mod platform;
pub mod renderer;
pub mod scene;

use glium::{Display, Surface};
use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextApi, ContextAttributes, ContextAttributesBuilder, GlProfile, Version},
    display::GetGlDisplay,
    prelude::{GlDisplay, NotCurrentGlContext},
    surface::{GlSurface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
use uuid::Uuid;
use winit::{
    dpi::LogicalSize,
    event_loop::EventLoop,
    raw_window_handle::HasWindowHandle,
    window::{Window, WindowAttributes},
};

use crate::{
    editor::interface::MainUi,
    renderer::render::EnigneRenderer,
    scene::{fly_camera::FlyCamera, scene::Scene},
};

pub struct Engine {
    event_loop: Option<EventLoop<()>>,

    pub window_attributes: WindowAttributes,
    pub context_attribs: ContextAttributes,

    pub window: Window,
    pub display: Display<WindowSurface>,

    window_size: (u32, u32),

    // --- Render --- //
    pub renderer: EnigneRenderer,
}

impl Engine {
    pub fn new() -> Self {
        let event_loop = EventLoop::new().expect("Failed to create EventLoop");
        let window_attributes = WindowAttributes::default()
            .with_title("Vertexa Engine")
            .with_inner_size(LogicalSize::new(1280, 720));
        let (window, cfg) = glutin_winit::DisplayBuilder::new()
            .with_window_attributes(Some(window_attributes.clone()))
            .build(&event_loop, ConfigTemplateBuilder::new(), |mut configs| {
                configs.next().unwrap()
            })
            .expect("Failed to create OpenGL window");
        let window = window.unwrap();
        let initial_size = window.inner_size();
        let initial_width = initial_size.width.max(1);
        let initial_height = initial_size.height.max(1);

        let raw_window_handle = window.window_handle().unwrap().as_raw();
        let context_attribs = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
            .with_profile(GlProfile::Core)
            .build(Some(raw_window_handle));
        let context = unsafe { cfg.display().create_context(&cfg, &context_attribs) }
            .expect("Failed to create OpenGL context");
        let surface_attribs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            window.window_handle().unwrap().as_raw(),
            NonZeroU32::new(initial_width).unwrap(),
            NonZeroU32::new(initial_height).unwrap(),
        );

        let surface = unsafe {
            cfg.display()
                .create_window_surface(&cfg, &surface_attribs)
                .expect("Failed to create OpenGL surface")
        };
        let context = context
            .make_current(&surface)
            .expect("Failed to make OpenGL context current");

        // Avoid rendering continuously between display refreshes when supported.
        if let Err(error) = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::new(1).unwrap())) {
            eprintln!("Could not enable vertical synchronization: {error}");
        }

        let display = glium::Display::from_context_surface(context, surface)
            .expect("Failed to create glium Display");

        Self {
            event_loop: Some(event_loop),
            window_attributes,
            context_attribs,
            window,
            renderer: EnigneRenderer::new(&display),
            display,
            window_size: (initial_width, initial_height),
        }
    }

    pub fn request_redraw(&mut self, scene: &Scene, camera: &FlyCamera, editor_ui: &mut MainUi) {
        let Some(mut target_frame) = Some(self.display.draw()) else {
            return;
        };
        self.window_size = target_frame.get_dimensions();

        self.renderer.draw_scene(&mut target_frame, scene, &self.display, camera);
        self.renderer.draw_ui(&mut target_frame, editor_ui, &self.window, scene, &self.display);
        target_frame.finish();
    }

    pub fn get_window_dimensions(&self) -> (u32, u32) {
        self.window_size
    }

    pub fn get_display(&self) -> &Display<WindowSurface> {
        &self.display
    }

    pub fn get_window(&self) -> &Window {
        &self.window
    }
}
