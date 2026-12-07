use crate::{
    editor::{explorer::Explorer, light_editor::lightEditor, properties::Properties}, scene::scene::{Scene, SceneAction},
};
use glium::Display;
use glutin::surface::WindowSurface;
use imgui::{Context, Ui, WindowFlags};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::WinitPlatform;

const TOOLBAR_HEIGHT: f32 = 48.0;
const RIGHT_PANEL_WIDTH: f32 = 320.0;
const LEFT_PANEL_WIDTH: f32 = 320.0;

pub struct MainUi {
    actions: Vec<SceneAction>,
    pub imgui_context: Context,
    pub imgui_platform: WinitPlatform,
    pub imgui_renderer: Renderer,
    explorer: Explorer,
    properties: Properties,
    light_editor: lightEditor,
}

impl MainUi {
    pub fn new(display: &Display<WindowSurface>) -> Self {
        let mut imgui_context = imgui::Context::create();
        imgui_context.set_ini_filename(None);
        imgui_context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        let imgui_renderer =
            Renderer::new(&mut imgui_context, display).expect("creating ImGui renderer");
        let imgui_platform = WinitPlatform::new(&mut imgui_context);

        Self {
            actions: Vec::new(),
            imgui_context,
            imgui_platform,
            imgui_renderer,
            explorer: Explorer::new(),
            properties: Properties::new(),
            light_editor: lightEditor::new(),
        }
    }

    pub fn take_actions(&mut self) -> Vec<SceneAction> {
        self.actions.append(&mut self.explorer.take_actions());
        self.actions.append(&mut self.properties.taka_actions());
        self.actions.append(&mut self.light_editor.take_actions());
        std::mem::take(&mut self.actions)
    }

    pub fn draw(
        &mut self,
        scene: &Scene,
        display: &Display<WindowSurface>,
    ) {
        let ui = self.imgui_context.frame();

        let display_size = ui.io().display_size;

        /*
                { --- Right Panel --- }
                Object Properties
        */

        ui.window("##studio-toolbar")
            .size(
                [display_size[0].max(1.0), TOOLBAR_HEIGHT],
                imgui::Condition::Always,
            )
            .position([0.0, 0.0], imgui::Condition::Always)
            .flags(
                WindowFlags::NO_TITLE_BAR
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_SAVED_SETTINGS,
            )
            .build(|| {
                ui.text("Vertexa Engine");
                ui.same_line();
                ui.text("|");
                ui.same_line();
                ui.text("Grid");
            });

        /*
            { --- Left Panel --- }
              Explorer | Physics
        */

        ui.window("##studio-left-panel")
            .size(
                [LEFT_PANEL_WIDTH, display_size[1] / 2.0 - TOOLBAR_HEIGHT],
                imgui::Condition::Always,
            )
            .position([0.0, TOOLBAR_HEIGHT], imgui::Condition::Always)
            .flags(
                WindowFlags::NO_TITLE_BAR
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_SAVED_SETTINGS,
            )
            .build(|| {
                if let Some(_tab_bar) = ui.tab_bar("##left-panel-tabs") {
                    if let Some(_tab) = ui.tab_item("Explorer") {
                        self.explorer.draw(ui, scene, display);
                    }

                    if let Some(_tab) = ui.tab_item("Light") {
                        self.light_editor.draw(ui, scene);
                    }
                }
            });

        /*
            { --- Left Buttom Panel --- }
                Explorer | Physics
        */

        ui.window("##studio-left-buttom-panel")
            .size(
                [LEFT_PANEL_WIDTH, display_size[1] / 2.0 + TOOLBAR_HEIGHT],
                imgui::Condition::Always,
            )
            .position([0.0, display_size[1] / 2.0], imgui::Condition::Always)
            .flags(
                WindowFlags::NO_TITLE_BAR
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_SAVED_SETTINGS,
            )
            .build(|| {
                if scene.selected_object.is_none() {
                    ui.text("Object not selected.");
                    return;
                }

                if let Some(_tab_bar) = ui.tab_bar("##left-panel-buttom-tabs") {
                    if let Some(_tab) = ui.tab_item("Properties") {
                        self.properties.draw(ui, scene);
                    }

                }
            });
    }
}
