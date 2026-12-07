use std::{collections::HashMap, num::NonZeroU32};

pub mod editor;
pub mod math;
pub mod platform;
pub mod renderer;
pub mod scene;

<<<<<<< Updated upstream
use glium::{Display, Frame, Program, Texture2d};
use glutin::{config::ConfigTemplateBuilder, context::{ContextAttributes, ContextAttributesBuilder}, display::GetGlDisplay, prelude::{GlDisplay, NotCurrentGlContext}, surface::{GlSurface, SurfaceAttributesBuilder, WindowSurface}};
use imgui::Context;
use imgui_glium_renderer::Renderer;
use imgui_winit_support::WinitPlatform;
use winit::{dpi::LogicalSize, event_loop::EventLoop, raw_window_handle::HasWindowHandle, window::{Window, WindowAttributes}};

use crate::scene::{material_mesh::MaterialMesh, scene::Scene};
=======
use glium::{Display, Surface};
use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextApi, ContextAttributes, ContextAttributesBuilder, GlProfile, Version},
    display::GetGlDisplay,
    prelude::{GlDisplay, NotCurrentGlContext},
    surface::{SurfaceAttributesBuilder, WindowSurface},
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
>>>>>>> Stashed changes

    pub window_attributes: WindowAttributes,
    pub context_attribs: ContextAttributes,

    pub window: Window,
    pub display: Display<WindowSurface>,

<<<<<<< Updated upstream
    pub imgui_context: Context,
    pub imgui_platform: WinitPlatform,
    pub imgui_renderer: Renderer,

    // --- Scene --- //
    pub scene: Option<Scene>,
    pub materials: HashMap<String, MaterialMesh>,

    // --- Render --- //
    pub default_vertex_shader: String,
    pub default_fragment_shader: String,
    pub default_geometry_shader: String,
    pub program: Option<Program>,
=======
    window_size: (u32, u32),

    // --- Render --- //
    pub renderer: EnigneRenderer,
>>>>>>> Stashed changes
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
<<<<<<< Updated upstream
        
        let surface = unsafe { cfg.display().create_window_surface(&cfg, &surface_attribs).expect("Failed to create OpenGL surface")};

        let context = context.make_current(&surface).expect("Failed to make OpenGL context current");
        surface.set_swap_interval(&context, glutin::surface::SwapInterval::DontWait).unwrap();
=======
>>>>>>> Stashed changes

        let surface = unsafe {
            cfg.display()
                .create_window_surface(&cfg, &surface_attribs)
                .expect("Failed to create OpenGL surface")
        };
        let context = context
            .make_current(&surface)
            .expect("Failed to make OpenGL context current");

        let display = glium::Display::from_context_surface(context, surface)
            .expect("Failed to create glium Display");

        Self {
            event_loop: Some(event_loop),
            window_attributes,
            context_attribs,
            window,
            renderer: EnigneRenderer::new(&display),
            display,
<<<<<<< Updated upstream
            target_frame: None,
            imgui_context,
            imgui_platform,
            imgui_renderer,

            scene: None,
            materials: HashMap::new(),


            default_vertex_shader: include_str!("renderer/shaders/default/vertex.glsl").into(),
            default_fragment_shader: include_str!("renderer/shaders/default/fragment.glsl").into(),
            default_geometry_shader: String::new(),
            program: None,
        }
    }

    pub fn set_shader(&mut self, vertex_shader: Option<&str>, fragment_shader: Option<&str>) {
        if let Some(vertex_shader) = vertex_shader {
            self.default_vertex_shader = vertex_shader.into();
=======
            window_size: (initial_width, initial_height),
        }
    }

    pub fn request_redraw(&mut self, scene: &Scene, camera: &FlyCamera, editor_ui: &mut MainUi) {
        let Some(mut target_frame) = Some(self.display.draw()) else {
            return;
>>>>>>> Stashed changes
        };
        self.window_size = target_frame.get_dimensions();

<<<<<<< Updated upstream
        if let Some(fragment_shader) = fragment_shader {
            self.default_fragment_shader = fragment_shader.into();
        }

        if !self.default_vertex_shader.is_empty() && !self.default_fragment_shader.is_empty() {
            self.program = glium::Program::from_source(&self.display, &self.default_vertex_shader, &self.default_fragment_shader, None).ok();
        }
    }

    // --- Texture 2D --- //
    pub fn loadTextureFromFile(&self, path: &str) -> Texture2d {
        let image = image::open(path)
            .expect("Failed to load texture image")
            .to_rgba8();
        let dimensions = image.dimensions();
        let raw_image = glium::texture::RawImage2d::from_raw_rgba_reversed(
            &image.into_raw(),
            dimensions,
        );
        Texture2d::new(&self.display, raw_image).expect("Failed to create texture")
    }

}
=======
        self.renderer.draw_scene(&mut target_frame, scene, &self.display, camera);
        self.renderer.draw_ui(&mut target_frame,editor_ui,&self.window,scene,&self.display);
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
>>>>>>> Stashed changes
