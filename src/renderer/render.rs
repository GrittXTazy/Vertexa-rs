<<<<<<< Updated upstream
<<<<<<< Updated upstream
use std::time::Instant;
use glium::{Display, Frame, Surface, glutin::surface::WindowSurface, winit::{event::WindowEvent, window::Window}};
use crate::{editor::explorer::Explorer, math::vertex::Vertex, scene::{fly_camera::FlyCamera, scene::Scene}};
=======
use glium::{Surface, implement_vertex};
use crate::{Engine, editor::ui::Ui_Handle, scene::{fly_camera::FlyCamera}};
use crate::math::vertex::Vertex;
>>>>>>> Stashed changes

pub fn global_draw(display: &Display<WindowSurface>, window: &Window, target: &mut Frame, egui_ctx: &mut egui_glium::EguiGlium, explorer: &mut Explorer, camera: &mut FlyCamera, scene: &mut Scene, last_frame: &mut f32) {
    let now = Instant::now().elapsed().as_secs_f32(); let dt = now - *last_frame;
    let indices = glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList);

    let vertex_shader_src = include_str!("shaders/default_vertex_shader.glsl");
    let fragment_shader_src = include_str!("shaders/default_fragment_shader.glsl");

    implement_vertex!(Vertex, position, normal, tex_coords);
    let program = glium::Program::from_source(display, vertex_shader_src, fragment_shader_src, None).unwrap();

    camera.update(0.02);
    scene.view = camera.view_matrix();

    let perspective = {
        let (width, height) = target.get_dimensions();
        let aspect_ratio = height as f32 / width as f32;
=======
use std::{collections::HashMap, rc::Rc};

use crate::math::vertex::Vertex;
use crate::{
    Engine,
    editor::interface::MainUi,
    scene::{fly_camera::FlyCamera, mesh::InstanceAttr, scene::Scene},
};
use glium::{Display, DrawParameters, Frame, Program, Surface, VertexBuffer, index::NoIndices};
use glutin::surface::WindowSurface;
use winit::window::Window;

pub struct EnigneRenderer {
    indices: NoIndices,

    program: Program,
    default_vertex_shader: String,
    default_fragment_shader: String,
    draw_parameters: DrawParameters<'static>,

    instance_cache: HashMap<usize, VertexBuffer<InstanceAttr>>,
    scratch: Vec<InstanceAttr>,
}

impl EnigneRenderer {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        let default_vertex_shader = include_str!("shaders/default_vertex_shader.glsl");
        let default_fragment_shader = include_str!("shaders/default_fragment_shader.glsl");

        let program = Program::from_source(
            display,
            &default_vertex_shader,
            &default_fragment_shader,
            None,
        )
        .expect("Cant");
        Self {
            indices: glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList),

            program,
            default_vertex_shader: default_vertex_shader.to_owned(),
            default_fragment_shader: default_fragment_shader.to_owned(),
            draw_parameters: glium::DrawParameters {
                depth: glium::Depth {
                    test: glium::draw_parameters::DepthTest::IfLess,
                    write: true,
                    ..Default::default()
                },
                backface_culling: glium::BackfaceCullingMode::CullClockwise,
                ..Default::default()
            },

            instance_cache: HashMap::new(),
            scratch: Vec::with_capacity(1024),
        }
    }

    fn find_shape<'a>(&self, scene: &'a Scene, key: usize) -> Option<&'a Rc<VertexBuffer<Vertex>>> {
        scene.objects.iter().find_map(|o| {
            o.mesh
                .shape
                .as_ref()
                .filter(|s| Rc::as_ptr(s) as usize == key)
        })
    }

    pub fn draw_scene<F: glium::backend::Facade>(&mut self, target_frame: &mut Frame, scene: &Scene, display: &F, camera: &FlyCamera) {
        target_frame.clear_color_and_depth((0.2, 0.2, 0.2, 1.0), 1.0);

        let mut groups: HashMap<usize, Vec<InstanceAttr>> = HashMap::new();
        for obj in &scene.objects {
            if let Some(shape) = &obj.mesh.shape {
                let key = Rc::as_ptr(shape) as usize;
                groups
                    .entry(key)
                    .or_default()
                    .push(InstanceAttr::from_object(obj));
            }
        }

        // 2. Для каждой группы — переиспользуем кэш-буфер, обновляем .write().
        for (key, instances) in groups {
            let Some(shape) = self.find_shape(scene, key) else {
                continue;
            };

            // получаем/создаём буфер нужной длины
            let buf = match self.instance_cache.get_mut(&key) {
                Some(b) if b.len() >= instances.len() => {
                    // обновляем только использованную часть
                    b.slice_mut(..instances.len()).unwrap().write(&instances);
                    b
                }
                _ => {
                    // (пере)создаём — если буфера нет или он мал
                    let new_buf =
                        VertexBuffer::dynamic(display, &instances).expect("instance buffer");
                    self.instance_cache.insert(key, new_buf);
                    self.instance_cache.get_mut(&key).unwrap()
                }
            };

            target_frame.draw(
                (&**shape, buf.per_instance().unwrap()),
                &self.indices,
                &self.program,
                &glium::uniform! {
                    view:         scene.view,
                    perspective:  scene.perspective.unwrap_or(scene.default_perspective),
                    u_light:      scene.lights.first().map(|light| light.position.to_array()).unwrap_or([0.0; 3]),
                    u_light_color: scene.lights.first().map(|light| light.color.to_array()).unwrap_or([1.0; 3]),
                    u_light_intensity: scene.lights.first().map(|light| light.intensity / 20.0).unwrap_or(1.0),
                    u_sun_direction: scene.sun.direction.normalize_or_zero().to_array(),
                    u_sun_color: scene.sun.color.to_array(),
                    u_sun_intensity: scene.sun.intensity,
                    diffuse_tex:  &scene.none_texture,
                    normal_tex:   &scene.none_texture
                },
                &self.draw_parameters,
            ).expect("draw instanced");
        }
    }

    pub fn draw_ui(&self, target_frame: &mut Frame, editor: &mut MainUi, window: &Window, scene: &Scene, display: &Display<WindowSurface>) {
        editor.draw(scene, display);

        let draw_data = editor.imgui_context.render();
        if draw_data.draw_lists_count() > 0 {
            editor.imgui_renderer.render(target_frame, draw_data).expect("rendering ImGui");
        }
    }

    pub fn draw_debug(&self) {
        return;
    }

    pub fn set_shader(&mut self, vertex_shader: Option<String>, fragment_shader: Option<String>) {
        if let Some(vertex_shader) = vertex_shader {
            self.default_vertex_shader = vertex_shader;
        };

        if let Some(fragment_shader) = fragment_shader {
            self.default_fragment_shader = fragment_shader;
        }
    }

    pub fn set_program(&mut self, program: Program) {
        self.program = program;
    }
>>>>>>> Stashed changes

    pub fn get_vertex_shader(&self) -> String {
        self.default_vertex_shader.clone()
    }

<<<<<<< Updated upstream
        let f = 1.0 / (fov / 2.0).tan();

        [
            [f * aspect_ratio, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (zfar + znear) / (zfar - znear), 1.0],
            [0.0, 0.0, -(2.0 * zfar * znear) / (zfar - znear), 0.0],
        ]
    };

    scene.set_perspective(&perspective);
    target.clear_color_and_depth((0.2, 0.2, 0.2, 1.0), 1.0);
    let params = glium::DrawParameters {
        depth: glium::Depth {
            test: glium::draw_parameters::DepthTest::IfLess,
            write: true,
            ..Default::default()
        },
        backface_culling: glium::BackfaceCullingMode::CullClockwise,
        ..Default::default()
    };
    scene.draw(target, &indices, &program, &params);
    
<<<<<<< Updated upstream
    egui_ctx.run(window, |ctx| {
        explorer.draw(ctx, scene);
    });
=======
    // --- Ui --- //

    let ui = engine.imgui_context.frame();
    ui_handle.draw(ui, &mut scene, &engine.display, &mut engine.materials);
    engine.imgui_platform.prepare_render(ui, &engine.window);
    engine.imgui_renderer.render(&mut target_frame, engine.imgui_context.render()).expect("rendering ImGui");
    ui_handle.explorer.apply_action(&mut scene);

    engine.target_frame = Some(target_frame);
    engine.scene = Some(scene);
>>>>>>> Stashed changes

    egui_ctx.paint(display, target);
}
=======
    pub fn get_fragment_shader(&self) -> String {
        self.default_fragment_shader.clone()
    }
}
>>>>>>> Stashed changes
