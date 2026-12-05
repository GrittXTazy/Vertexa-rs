use std::collections::HashMap;

use glium::{GlObject, Texture2d};
use imgui::{TextureId, Ui};

use crate::{Engine, scene::{material_mesh::MaterialMesh, scene::Scene}};

pub struct MaterialCreator{
    pub selected_texture: Option<Texture2d>,
    pub material_to_delete: Option<String>,
}

impl MaterialCreator {
    pub fn new() -> Self {
        Self {
            selected_texture: None,
            material_to_delete: None,
        }
    }

    pub fn draw_content(&mut self, ui: &Ui, scene: &mut Scene, materials: &mut HashMap<String, MaterialMesh>) {
        ui.text("Texture:");
        ui.same_line();
            if let Some(tex) = self.selected_texture.as_ref() {
                if ui.image_button("Texture", TextureId::new(tex.get_id() as usize), [50.0, 50.0]) {
                    print!("Texture")
                }
            } else {
                if ui.button_with_size("Select Texture", [50.0, 50.0]) {
                    print!("Select Texture");
                }
            }
        ui.same_line();

        ui.separator();

        if let Some(id) = scene.selected_object {
            let Some(obj) = scene.get_object_by_id_mut(id) else { return; };
            let mut emissive_color = obj.material.emissive_color;

            let original_material = obj.material.clone();
            let preview = materials.keys().next().map(String::as_str).unwrap_or("Select Material");
            let mut new_present_name = "Material".to_string();

            ui.separator();

            if let Some(_combo) = ui.begin_combo("Material Preset", preview) {
                for (name, material) in materials.iter() {
                    if ui.selectable(name.as_str()) {
                        self.material_to_delete = Some(name.clone());
                        obj.material = material.clone();
                    }
                }
            }

            if let Some(name) = self.material_to_delete.as_ref() && materials.len() > 0 {
                if ui.button("Delete") {
                    materials.remove(name);
                };
            }

            ui.separator();

            ui.input_text("Name", &mut new_present_name).build();
            ui.slider_config("Metalness", 0.0, 1.0).build(&mut obj.material.metalness);
            ui.slider_config("Roughness", 0.0, 1.0).build(&mut obj.material.roughness);
            ui.slider_config("Transmission", 0.0, 1.0).build(&mut obj.material.transmission);
            ui.slider_config("Emissive Intensity", 0.0, 1.0).build(&mut obj.material.emissive_intensity);
            if ui.color_edit4_config("Emissive Color", &mut emissive_color)
                .build() {
                obj.material.emissive_color = emissive_color;
            };

            ui.separator();

            if ui.button("Save preset") {
                materials.insert(new_present_name, obj.material.clone());
            }

            ui.same_line();

            if ui.button("Cancel") {
                obj.material = original_material;
            }
        }
    }
}