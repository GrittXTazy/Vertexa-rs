use glam::Vec3;
use imgui::{TreeNodeFlags, Ui};

use crate::scene::scene::{Scene, SceneAction};

pub struct lightEditor{
    actions: Vec<SceneAction>,
}

impl lightEditor {
    pub fn new() -> Self {
        Self{
            actions: Vec::new(),
        }
    }

    pub fn take_actions(&mut self) -> Vec<SceneAction> {
        std::mem::take(&mut self.actions)
    }

    pub fn draw(&mut self, ui: &Ui, scene: &Scene) {
        if ui.collapsing_header("Sun", TreeNodeFlags::empty()) {
            let mut color = scene.sun.color.to_array();
            let mut direction = scene.sun.direction;
            let mut intensity = scene.sun.intensity;

            if ui.color_edit3_config("Sun Color", &mut color).build() {
                self.actions.push(SceneAction::SunSetColor(Vec3::from_array(color)));
            };

            if ui.slider_config("Dir X", -1.0, 1.0).build(&mut direction.x) {
                self.actions.push(SceneAction::SunSetDirectionX(direction.x));
            }
            if ui.slider_config("Dir Y", -1.0, 1.0).build(&mut direction.y) {
                self.actions.push(SceneAction::SunSetDirectionY(direction.y));
            }
            if ui.slider_config("Dir Z", -1.0, 1.0).build(&mut direction.z) {
                self.actions.push(SceneAction::SunSetDirectionZ(direction.z));
            }

            if ui.slider_config("Intensity", 0.0, 100.0).build(&mut intensity) {
                self.actions.push(SceneAction::SunSetIntensity(intensity));
            }
        }
    }
}
