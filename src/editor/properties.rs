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
}
