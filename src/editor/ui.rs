use imgui::Ui;

use crate::{editor::{explorer::Explorer, properties::Properties}, scene::{scene::Scene}};

#[derive(Debug, Clone)]
pub struct some_window{
    pub visible: bool,
    pub content: fn(&Ui, &Scene),
}

impl some_window{
    pub fn new(func: fn(&Ui, &Scene)) -> Self{
        Self{
            visible: false,
            content: func
        }
    }
}

#[derive(Debug, Clone)]
pub struct Ui_Handle {
    pub explorer: Explorer,
    pub properties: Properties,

    pub some_windows: Vec<some_window>,
}

impl Ui_Handle{
    pub fn new() -> Self {
        Self{
            explorer: Explorer::new(),
            properties: Properties::new(),

            some_windows: Vec::new(),
        }
    }

    pub fn draw(&mut self, ui: &Ui, scene: &mut Scene) {
        self.explorer.draw(ui, scene, &self.clone());
        self.properties.draw(ui, scene);

        for v in &self.some_windows {
            if !v.visible { continue; }
            (v.content)(ui, scene);
        }
    }
}