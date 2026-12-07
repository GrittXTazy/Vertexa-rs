<<<<<<< Updated upstream
use crate::scene::{object::Object, scene::Scene};
use glam::Vec3;
use imgui::{TreeNodeFlags, Ui};

#[derive(Debug, Clone)]
pub struct Properties {}

impl Properties {
    pub fn new() -> Self {
        Self {}
    }

    fn draw_position_editor(&mut self, ui: &Ui, obj: &mut Object) {
        let mut position = obj.position.to_array();
        let mut rotation = obj.rotation.to_array();
        let mut scale = obj.scale.to_array();

        if ui.collapsing_header("Transformation", TreeNodeFlags::empty()) {
            if ui.input_float3("Position", &mut position).build() {
                obj.position = glam::Vec3::from_array(position);
            }

            if ui.input_float3("Rotation", &mut rotation).build() {
                obj.rotation = glam::Vec3::from_array(rotation);
            }

            if ui.input_float3("Scale", &mut scale).build() {
                obj.scale = glam::Vec3::from_array(scale);
            }

            if ui.button("Up") {
                obj.set_position(Vec3::new(0.0, 10.0, 0.0));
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
        let mut color = obj.get_color().to_array();
        let mut emissive_color = obj.material.emissive_color;

        if ui.collapsing_header("Appearance", TreeNodeFlags::empty()) {
            if ui.color_edit4_config("Color", &mut color).build() {
                obj.color = color;
            };
        }
    }

    pub fn draw_content(&mut self, ui: &Ui, scene: &mut Scene, physics_running: bool) {
        let Some(selected_object) = scene.selected_object else {
            ui.text_wrapped("Select an object in Explorer to inspect its properties.");
            return;
        };

        let Some(obj) = scene.get_object_by_id_mut(selected_object) else {
            ui.text_wrapped("The selected object is no longer available.");
            return;
        };

        if physics_running {
            ui.text_wrapped("Transform editing is disabled while physics is running.");
        } else {
            self.draw_position_editor(ui, obj);
        }
        self.draw_data_editor(ui, obj);
        self.draw_appearance_editor(ui, obj);
    }
=======
use imgui::{TreeNodeFlags, Ui};

use crate::scene::scene::{Scene, SceneAction};

pub struct Properties {
    actions: Vec<SceneAction>,
}

impl Properties {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }

    pub fn taka_actions(&mut self) -> Vec<SceneAction> {
        std::mem::take(&mut self.actions)
    }

    pub fn draw(&mut self, ui: &Ui, scene: &Scene) {
        let Some(obj) = scene.get_selected_object() else {
            return;
        };

        if ui.collapsing_header("Transformation", TreeNodeFlags::empty()) {

            let mut pos = obj.position.to_array();
            let mut rot = obj.rotation.to_array();
            let mut scale = obj.scale.to_array();

            if ui.input_float3("Position", &mut pos).build() {
                self.actions
                    .push(SceneAction::SetObjectPosition(obj.id, pos));
            };

            if ui.slider_config("Rotation X", 0.0, 3.0).build(&mut rot[0]) {
                self.actions.push(SceneAction::SetObjectRotationX(obj.id, rot[0]));
            }
            if ui.slider_config("Rotation Y", 0.0, 3.0).build(&mut rot[1]) {
                self.actions.push(SceneAction::SetObjectRotationY(obj.id, rot[1]));
            }
            if ui.slider_config("Rotation Z", 0.0, 3.0).build(&mut rot[2]) {
                self.actions.push(SceneAction::SetObjectRotationZ(obj.id, rot[2]));
            }

            if ui.input_float3("Scale", &mut scale).build() {
                self.actions
                    .push(SceneAction::SetObjectScale(obj.id, scale));
            };
        }
    }
>>>>>>> Stashed changes
}
