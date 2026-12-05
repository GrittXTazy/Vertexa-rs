use std::collections::HashMap;

use glium::{Display, glutin::surface::WindowSurface};
use imgui::{Condition, Ui, WindowFlags};

use crate::{
    editor::{
        explorer::Explorer, gizmo::GizmoEditor, material_creator::MaterialCreator, performance::PerformanceStats, physics::PhysicsUi, properties::Properties,
    }, scene::{material_mesh::MaterialMesh, scene::Scene},
};

const TOOLBAR_HEIGHT: f32 = 48.0;
const RIGHT_PANEL_WIDTH: f32 = 320.0;

#[derive(Debug, Clone)]
pub struct EditorWindow {
    pub visible: bool,
    pub name: &'static str,
}

pub struct Ui_Handle {
    pub explorer: Explorer,
    pub properties: Properties,
    pub performance: PerformanceStats,
    pub physics: PhysicsUi,
    pub gizmo: GizmoEditor,
    pub material_creator: MaterialCreator,
    pub windows: Vec<EditorWindow>,
}

impl Ui_Handle {
    pub fn new() -> Self {
        Self {
            explorer: Explorer::new(),
            properties: Properties::new(),
            performance: PerformanceStats::new(),
            physics: PhysicsUi::new(),
            gizmo: GizmoEditor::new(),
            material_creator: MaterialCreator::new(),
            windows: vec![
                EditorWindow {
                    visible: true,
                    name: "Explorer",
                },
                EditorWindow {
                    visible: true,
                    name: "Properties",
                },
                EditorWindow {
                    visible: true,
                    name: "Material Creator"
                },
                EditorWindow {
                    visible: true,
                    name: "Performance",
                },
                EditorWindow {
                    visible: true,
                    name: "Physics",
                },
                EditorWindow {
                    visible: true,
                    name: "Gizmo",
                },
            ],
        }
    }

    pub fn draw(&mut self, ui: &Ui, scene: &mut Scene, display: &Display<WindowSurface>, materials: &mut HashMap<String, MaterialMesh>) {
        let display_size = ui.io().display_size;
        let physics_running = self.physics.is_running();

        ui.window("##studio-toolbar")
            .size(
                [display_size[0].max(1.0), TOOLBAR_HEIGHT],
                Condition::Always,
            )
            .position([0.0, 0.0], Condition::Always)
            .flags(
                      WindowFlags::NO_TITLE_BAR
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_SAVED_SETTINGS,
            )
            .build(|| {
                ui.text("Vertexa Studio");
                ui.same_line();
                ui.text("|");
                ui.same_line();
                self.gizmo.draw_toolbar(ui, physics_running);
            });

        if self.panel_visible("Explorer") {
            self.explorer.draw(ui, scene, &mut self.windows, display);
        }

        let inspector_visible = ["Properties", "Performance", "Physics", "Material Creator"].iter().any(|name| self.panel_visible(name));
        if inspector_visible {
            ui.window("Inspector")
                .size([RIGHT_PANEL_WIDTH, (display_size[1] - TOOLBAR_HEIGHT).max(1.0)], Condition::Always)
                .position([(display_size[0] - RIGHT_PANEL_WIDTH).max(0.0), TOOLBAR_HEIGHT,],Condition::Always)
                .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE)
                .build(|| {
                    if let Some(_tab_bar) = ui.tab_bar("##inspector-tabs") {
                        if self.panel_visible("Properties") {
                            if let Some(_tab) = ui.tab_item("Properties") {
                                self.properties.draw_content(ui, scene, physics_running);
                            }
                        }

                        if self.panel_visible("Physics") {
                            if let Some(_tab) = ui.tab_item("Physics") {
                                self.physics.draw_content(ui, scene);
                            }
                        }

                        if self.panel_visible("Material Creator") {
                            if let Some(_tab) = ui.tab_item("Material Creator") {
                                self.material_creator.draw_content(ui, scene, materials);
                            }
                        }

                        if self.panel_visible("Performance") {
                            if let Some(_tab) = ui.tab_item("Performance") {
                                let visible_objects = scene.objects.iter().filter(|object| object.visible).count();
                                self.performance.draw_content(ui, display, visible_objects, scene.lights.len());
                            }
                        }
                    }
                });
        }

        if self.panel_visible("Gizmo") {
            self.gizmo.draw_overlay(ui, scene, physics_running);
        } else {
            self.gizmo.cancel_drag();
        }
    }

    fn panel_visible(&self, name: &str) -> bool {
        self.windows.iter().find(|window| window.name == name).is_some_and(|window| window.visible)
    }

    pub fn record_frame(&mut self) {
        self.performance.record_frame();
    }
}
