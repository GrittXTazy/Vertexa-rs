use glam::Vec4;
use glutin::surface::SurfaceType::Window;
use imgui::{TreeNodeFlags, Ui, WindowFlags};
use crate::scene::{object::Object, scene::Scene};

#[derive(Debug, Clone)]
pub struct Properties{

}

impl Properties {
    pub fn new() -> Self {
        Self{

        }
    }

    fn draw_position_editor(&mut self, ui: &Ui, obj: &mut Object) {
        let mut position = obj.position.unwrap_or(glam::Vec3::ZERO).to_array();
        let mut rotation = obj.rotation.unwrap_or(glam::Vec3::ZERO).to_array();
        let mut scale = obj.scale.unwrap_or(glam::Vec3::ZERO).to_array();
        
        if ui.collapsing_header("Transformation", TreeNodeFlags::empty()) {
            if ui.input_float3("Position", &mut position).build() {
                obj.position = Some(glam::Vec3::from_array(position));
            }

            if ui.input_float3("Rotation", &mut rotation).build() {
                obj.rotation = Some(glam::Vec3::from_array(rotation));
            }

            if ui.input_float3("Scale", &mut scale).build() {
                obj.scale = Some(glam::Vec3::from_array(scale));
            }
        }
    }

    fn draw_data_editor(&mut self, ui: &Ui, obj: &mut Object) {
        let mut name = obj.name.clone();
        let id = obj.id.clone();

        if ui.collapsing_header("Data", TreeNodeFlags::empty()) {
            if ui.input_text("Name", &mut name).build() {
                obj.name = name;
            }
        } 
    }

    fn draw_appearance_editor(&mut self, ui: &Ui, obj: &mut Object) {
        let mut color = obj.color.clone().to_array();

        if ui.collapsing_header("Appearance", TreeNodeFlags::empty()) {
            if ui.color_edit4_config("Color", &mut color).build() {
                obj.color = Vec4::from_array(color);
            };
   
            if ui.button("Open file") {
                return;
            }
        }
    }

    pub fn draw(&mut self, ui: &Ui, scene: &mut Scene) {
        ui.window("Properties")
        .size([260.0, 620.0], imgui::Condition::FirstUseEver)
        .position([0.0, 0.0], imgui::Condition::FirstUseEver)
        .flags(WindowFlags::NO_COLLAPSE)
        .build(|| {
            if let Some(selected_object) = scene.selected_object.as_ref() {
                let obj = scene.get_object_by_id_mut(selected_object.clone());

                if let Some(obj) = obj {
                    self.draw_position_editor(ui, obj);
                    self.draw_data_editor(ui, obj);
                    self.draw_appearance_editor(ui, obj);
                }
            }
        });
    }
}