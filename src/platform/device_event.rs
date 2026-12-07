use winit::keyboard::KeyCode::Escape;

use crate::scene::fly_camera::FlyCamera;

pub fn parse_device_events(event: glium::winit::event::DeviceEvent, camera: &mut FlyCamera) {
    match event {
        glium::winit::event::DeviceEvent::MouseMotion { delta } => {
            camera.handle_mouse_motion(delta);
        }
        _ => (),
    }
}
