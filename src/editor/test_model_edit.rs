use egui_glium::egui_winit::egui::{self, Context};
use crate::scene::scene::Scene;

pub fn test_model_edit_draw(ctx: &mut Context, scene: &mut Scene) {
    egui::SidePanel::right("Editor").show(ctx, |ui| {
        ui.heading("Vertex editor");

        for (index, obj) in scene.objects.iter_mut().enumerate() {
            let mut position = obj.position.unwrap_or_default();

            ui.collapsing(format!("Object {index}"), |ui| {
                ui.label("Object position");
                ui.horizontal(|ui| {
                    ui.label("X");
                    ui.add(egui::DragValue::new(&mut position.x).speed(0.01));
                    ui.label("Y");
                    ui.add(egui::DragValue::new(&mut position.y).speed(0.01));
                    ui.label("Z");
                    ui.add(egui::DragValue::new(&mut position.z).speed(0.01));
                });

                ui.separator();
                ui.label("Vertices");
                for (vertex_index, vertex) in obj.mesh.vertices.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("Vertex {vertex_index}"));
                        ui.add(egui::DragValue::new(&mut vertex.position[0]).speed(0.01).prefix("X "));
                        ui.add(egui::DragValue::new(&mut vertex.position[1]).speed(0.01).prefix("Y "));
                        ui.add(egui::DragValue::new(&mut vertex.position[2]).speed(0.01).prefix("Z "));
                    });
                }
            });

            if position != obj.position.unwrap_or_default() {
                obj.position = Some(position);
                obj.mesh.set_transformation([position.x, position.y, position.z], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
            }
        }
    });
}