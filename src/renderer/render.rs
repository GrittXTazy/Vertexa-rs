use glium::{Surface, implement_vertex};
use crate::{Engine, editor::ui::Ui_Handle, scene::{self, fly_camera::FlyCamera}};
use crate::math::vertex::Vertex;

pub fn global_draw(engine: &mut Engine, ui_handle: &mut Ui_Handle, camera: &mut FlyCamera) {
    let indices = glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList);

    let Some(mut scene) = engine.scene.take() else { return; };
    let Some(mut target_frame) = engine.target_frame.take() else {
        engine.scene = Some(scene);
        return;
    };

    implement_vertex!(Vertex, position, normal, tex_coords);

    camera.update(0.02);
    
    scene.set_view(camera.view_matrix());

    let perspective = {
        let (width, height) = target_frame.get_dimensions();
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
    target_frame.clear_color_and_depth((0.2, 0.2, 0.2, 1.0), 1.0);
    let params = glium::DrawParameters {
        depth: glium::Depth {
            test: glium::draw_parameters::DepthTest::IfLess,
            write: true,
            ..Default::default()
        },
        backface_culling: glium::BackfaceCullingMode::CullClockwise,
        ..Default::default()
    };
    scene.draw(&mut target_frame, &indices, &params, engine);
    
    // --- Ui --- //

    let ui = engine.imgui_context.frame();
    ui_handle.draw(ui, &mut scene);
    engine.imgui_platform.prepare_render(ui, &engine.window);
    engine.imgui_renderer.render(&mut target_frame, engine.imgui_context.render()).expect("rendering ImGui");
    ui_handle.explorer.apply_action(&mut scene);

    engine.target_frame = Some(target_frame);
    engine.scene = Some(scene);

}