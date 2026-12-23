use std::{path::{Path, PathBuf}, rc::Rc};

use glium::{Display, Texture2d, glutin::surface::WindowSurface};
use imgui::{TreeNodeFlags, Ui};
use uuid::Uuid;

use crate::scene::scene::{Scene, SceneAction};

pub struct Properties {
    actions: Vec<SceneAction>,
    texture_object: Option<Uuid>,
    texture_path: String,
    texture_error: Option<String>,
}

impl Properties {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            texture_object: None,
            texture_path: String::new(),
            texture_error: None,
        }
    }

    pub fn taka_actions(&mut self) -> Vec<SceneAction> {
        std::mem::take(&mut self.actions)
    }

    fn load_texture(&mut self, id: Uuid, path: &Path, display: &Display<WindowSurface>) {
        let result = (|| -> Result<Texture2d, String> {
            let image = image::ImageReader::open(path).map_err(|error| error.to_string())?
                .decode().map_err(|error| error.to_string())?.to_rgba8();
            let dimensions = image.dimensions();
            let pixels = image.into_raw();
            let raw = glium::texture::RawImage2d::from_raw_rgba_reversed(&pixels, dimensions);
            Texture2d::new(display, raw).map_err(|error| error.to_string())
        })();
        match result {
            Ok(texture) => {
                self.actions.push(SceneAction::SetObjectDiffuseTexture(id, Some(Rc::new(texture)), Some(path.to_path_buf())));
                self.texture_error = None;
            }
            Err(error) => self.texture_error = Some(error),
        }
    }

    pub fn draw(&mut self, ui: &Ui, scene: &Scene, display: &Display<WindowSurface>) {
        let Some(obj) = scene.get_selected_object() else {
            return;
        };
        if self.texture_object != Some(obj.id) {
            self.texture_object = Some(obj.id);
            self.texture_path = obj.material.diffuse_path.as_ref()
                .map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
            self.texture_error = None;
        }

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

        if ui.collapsing_header("Texture", TreeNodeFlags::empty()) {
            ui.input_text("Image path", &mut self.texture_path).build();
            if ui.button("Load") && !self.texture_path.is_empty() {
                let path = PathBuf::from(&self.texture_path);
                self.load_texture(obj.id, &path, display);
            }
            #[cfg(windows)]
            {
                ui.same_line();
                if ui.button("Browse") {
                    if let Some(path) = crate::editor::texture_picker::pick_texture() {
                        self.texture_path = path.to_string_lossy().into_owned();
                        self.load_texture(obj.id, &path, display);
                    }
                }
            }
            ui.same_line();
            if ui.button("Clear") {
                self.texture_path.clear();
                self.texture_error = None;
                self.actions.push(SceneAction::SetObjectDiffuseTexture(obj.id, None, None));
            }
            if let Some(error) = &self.texture_error {
                ui.text_colored([1.0, 0.35, 0.3, 1.0], error);
            }
        }
    }
}
