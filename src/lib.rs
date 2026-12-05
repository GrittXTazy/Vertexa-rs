use std::{collections::HashMap, num::NonZeroU32};

pub mod math;
pub mod platform;
pub mod scene;
pub mod editor;
pub mod renderer;

use glium::{Display, Frame, Program, Texture2d};
use glutin::{config::ConfigTemplateBuilder, context::{ContextAttributes, ContextAttributesBuilder}, display::GetGlDisplay, prelude::{GlDisplay, NotCurrentGlContext}, surface::{GlSurface, SurfaceAttributesBuilder, WindowSurface}};
use imgui::Context;
use imgui_glium_renderer::Renderer;
use imgui_winit_support::WinitPlatform;
use winit::{dpi::LogicalSize, event_loop::EventLoop, raw_window_handle::HasWindowHandle, window::{Window, WindowAttributes}};

use crate::scene::{material_mesh::MaterialMesh, scene::Scene};

pub struct Engine{
    pub event_loop: Option<EventLoop<()>>,
    
    pub window_attributes: WindowAttributes,
    pub context_attribs: ContextAttributes,

    pub window: Window,
    pub display: Display<WindowSurface>,
    pub target_frame: Option<Frame>,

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
}

impl Engine{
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

        let context_attribs = ContextAttributesBuilder::new()
            .build(Some(window.window_handle().unwrap().as_raw()));

        let context = unsafe {cfg.display().create_context(&cfg, &context_attribs).expect("Failed to create OpenGL context")};
        let surface_attribs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            window.window_handle().unwrap().as_raw(),
            NonZeroU32::new(1024).unwrap(),
            NonZeroU32::new(768).unwrap(),
        );
        
        let surface = unsafe { cfg.display().create_window_surface(&cfg, &surface_attribs).expect("Failed to create OpenGL surface")};

        let context = context.make_current(&surface).expect("Failed to make OpenGL context current");
        surface.set_swap_interval(&context, glutin::surface::SwapInterval::DontWait).unwrap();

        let mut imgui_context = imgui::Context::create();
        imgui_context.set_ini_filename(None);
        imgui_context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);

        let display = glium::Display::from_context_surface(context, surface).expect("Failed to create glium Display");
        let imgui_renderer = Renderer::new(&mut imgui_context, &display)
            .expect("creating ImGui renderer");
        let imgui_platform = WinitPlatform::new(&mut imgui_context);

        Self {
            event_loop: Some(event_loop),
            window_attributes,
            context_attribs,
            window,
            display,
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
        };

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