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

        let fov: f32 = 3.141592 / 3.0;
        let zfar = 1024.0;
        let znear = 0.1;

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