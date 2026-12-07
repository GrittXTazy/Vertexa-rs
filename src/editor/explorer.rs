<<<<<<< Updated upstream
<<<<<<< Updated upstream
use crate::{editor::node::{BaseNode, NodeId}, scene::scene::Scene};
use egui_glium::egui_winit::egui::{self, Context, Sense, Ui, collapsing_header::CollapsingState};

=======
use crate::{
    editor::{
        node::{BaseNode, NodeId},
        ui::EditorWindow,
    }, scene::{mesh::Mesh, scene::Scene},
};

use glam::Vec3;
use glium::Display;
use glutin::{surface::WindowSurface};
use imgui::{Condition, DragDropFlags, TreeNodeFlags, Ui, WindowFlags};
use rapier3d::dynamics::RigidBodyType;
use std::collections::HashSet;

#[derive(Debug, Clone)]
>>>>>>> Stashed changes
pub enum Action {
    Select(NodeId),
    Reparent{ id: NodeId, to: Option<NodeId>},
    ToggleVisible(NodeId),
}

pub struct Explorer {
    pub filter: String,
    pub selected: Option<NodeId>,
    pub actions: Vec<Action>,
=======
use std::collections::HashSet;

use crate::{
    editor::node::{BaseNode, NodeId},
    scene::scene::{Scene, SceneAction},
};
use glium::Display;
use glutin::surface::WindowSurface;
use imgui::{DragDropFlags, TreeNodeFlags, Ui};

pub struct Explorer {
    actions: Vec<SceneAction>,
    selected: Option<NodeId>,
    filter: String,
>>>>>>> Stashed changes
}

impl Explorer {
    pub fn new() -> Self {
        Self {
<<<<<<< Updated upstream
            filter: String::new(),
            selected: None,
=======
>>>>>>> Stashed changes
            actions: Vec::new(),
            selected: None,
            filter: String::new(),
        }
    }

<<<<<<< Updated upstream
<<<<<<< Updated upstream
    fn node_matches_filter(&self, node: &BaseNode, scene: &Scene, filter: &str) -> bool {filter.is_empty() || node.name.to_lowercase().contains(filter) || node.childrens.iter().any(|child_id| {
        scene.get_node_by_node_id(child_id.clone()).is_some_and(|child| self.node_matches_filter(&child, scene, filter))})
=======
    fn node_matches_filter(&self, node: &BaseNode, scene: &Scene, filter: &str, visited: &mut HashSet<u64>) -> bool {
        if !visited.insert(node.id.0) { return false; }
=======
    pub fn update(&mut self, scene: &mut Scene) {
        //self.apply_action(scene);
    }

    fn node_matches_filter(
        &self,
        node: &BaseNode,
        scene: &Scene,
        filter: &str,
        visited: &mut HashSet<u64>,
    ) -> bool {
        if !visited.insert(node.id.0) {
            return false;
        }
>>>>>>> Stashed changes

        filter.is_empty()
            || node.name.to_lowercase().contains(filter)
            || node.childrens.iter().any(|child_id| {
                scene
                    .get_node_by_node_id(child_id.clone())
                    .is_some_and(|child| self.node_matches_filter(&child, scene, filter, visited))
            })
    }

<<<<<<< Updated upstream
    fn draw_node(&mut self, ui: &Ui, node_id: NodeId, scene: &mut Scene, filter: &str, display: &Display<WindowSurface>) {
        let Some(node) = scene.get_node_by_node_id(node_id.clone()) else { return; };
        let Some(obj) = scene.get_object_by_node_id(node_id.clone()) else { return; };
=======
    pub fn draw_node(
        &mut self,
        ui: &Ui,
        node_id: NodeId,
        scene: &Scene,
        filter: &str,
        display: &Display<WindowSurface>,
    ) {
        let Some(node) = scene.get_node_by_node_id(node_id.clone()) else {
            return;
        };
        let Some(obj) = scene.get_object_by_node_id(node_id.clone()) else {
            return;
        };
>>>>>>> Stashed changes

        let mut visited = HashSet::new();
        if !self.node_matches_filter(&node, scene, filter, &mut visited) { return; }

        let is_selected = scene
            .selected_object
            .as_ref()
            .is_some_and(|selected| selected == &obj.id);
        let is_visible = scene
            .objects
            .iter()
            .find(|object| object.node_id.0 == node.id.0)
            .is_some_and(|object| object.visible);
<<<<<<< Updated upstream
=======

>>>>>>> Stashed changes
        ui.small_button(if is_visible { "V" } else { "H" });
        if ui.is_item_clicked() {
            self.actions
                .push(SceneAction::SetVisible(obj.id.clone(), !is_visible));
        }
        ui.same_line();

        let icon = if node.childrens.is_empty() { "▢" } else { "◈" };
        let label = format!("{icon} {}###node-{}", node.name, node.id.0);
        let mut flags = TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW;
<<<<<<< Updated upstream
        
        if is_selected { flags |= TreeNodeFlags::SELECTED;}
        if node.childrens.is_empty() { flags |= TreeNodeFlags::LEAF | TreeNodeFlags::NO_TREE_PUSH_ON_OPEN; }
        
        let token = ui.tree_node_config(label).flags(flags).push();
        if ui.is_item_clicked() && scene.get_object_by_node_id(node.id.clone()).is_some() {
            self.actions.push(Action::Select(node.id.clone()));
        }

        if let Some(_popup) = ui.begin_popup_context_item() {
            if ui.menu_item("Add") {
                if let Some(_popup) = ui.begin_popup_context_item() {
                    if ui.menu_item("Cube") {
                        scene.new_object(
                            "Object",
                            Mesh::cube_with_buffer(display).expect("creating cube mesh"),
                            None,
                            None,
                            None,
                            Some(Vec3::new(1.0, 1.0, 1.0)),
                            Some(RigidBodyType::Dynamic),
                        );
                    }
                }
            }
            if ui.menu_item(if is_visible { "Hide" } else { "Show" }) {
                self.actions.push(Action::ToggleVisible(node.id.clone()));
            }
=======

        if is_selected {
            flags |= TreeNodeFlags::SELECTED;
        }
        if node.childrens.is_empty() {
            flags |= TreeNodeFlags::LEAF | TreeNodeFlags::NO_TREE_PUSH_ON_OPEN;
        }

        let token = ui.tree_node_config(label).flags(flags).push();

        if ui.is_item_clicked() && scene.get_object_by_node_id(node.id.clone()).is_some() {
            self.actions.push(SceneAction::SelectObejct(obj.id.clone()));
>>>>>>> Stashed changes
        }

        if let Some(source) = ui
            .drag_drop_source_config("SCENE_NODE")
            .begin_payload(node.id.0)
        {
            ui.text(format!("Moving {}", node.name));
            source.end();
        }

        if let Some(target) = ui.drag_drop_target() {
            if let Some(Ok(payload)) =
                target.accept_payload::<u64, _>("SCENE_NODE", DragDropFlags::empty())
            {
                if payload.delivery && payload.data != node.id.0 {
                    if let Some(source) = scene.get_object_by_node_id(NodeId(payload.data)) {
                        self.actions.push(SceneAction::ReparentObject {
                            from: source.id.clone(),
                            to: Some(obj.id.clone()),
                        });
                    }
                }
            }
            target.pop();
        }

        if let Some(_token) = token {
            for child_id in &node.childrens {
                self.draw_node(ui, child_id.clone(), scene, filter, display);
            }
        }
    }

    fn draw_root_drop_zone(&mut self, ui: &Ui, scene: &Scene) {
        if let Some(target) = ui.drag_drop_target() {
            if let Some(Ok(payload)) =
                target.accept_payload::<u64, _>("SCENE_NODE", DragDropFlags::empty())
            {
                if payload.delivery {
                    if let Some(object) = scene.get_object_by_node_id(NodeId(payload.data)) {
                        self.actions.push(SceneAction::ReparentObject {
                            from: object.id,
                            to: None,
                        });
                    }
                }
            }
            target.pop();
        }
    }

<<<<<<< Updated upstream
    pub fn draw(&mut self, ui: &Ui, scene: &mut Scene, windows: &mut [EditorWindow], display: &Display<WindowSurface>) {
        let display_size = ui.io().display_size;
        let filter = self.filter.trim().to_lowercase();
        let roots: Vec<_> = scene
            .nodes
            .iter()
            .filter(|node| {
                !scene.nodes.iter().any(|parent| {
                    parent
                        .childrens
                        .iter()
                        .any(|child_id| child_id.0 == node.id.0)
                })
            })
            .map(|node| node.id.clone())
            .collect();

        ui.window("Explorer")
            .size(
                [260.0, (display_size[1] - 48.0).max(1.0)],
                Condition::Always,
            )
            .position([0.0, 48.0], Condition::Always)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE)
            .build(|| {
                if let Some(_tab_bar) = ui.tab_bar("##explorer-tabs") {
                    if let Some(_tab_item) = ui.tab_item("Explorer") {
                        ui.text(format!("Scene  |  {} objects", scene.objects.len()));
                        ui.input_text("##scene-filter", &mut self.filter)
                            .hint("Filter by name")
                            .build();
                        ui.separator();

                        for root in &roots {
                            self.draw_node(ui, root.clone(), scene, &filter, display);
                        }
                        self.draw_root_drop_zone(ui);
                    }
                    if let Some(_tab_item) = ui.tab_item("Windows") {
                        for window in windows {
                            ui.checkbox(window.name, &mut window.visible);
                        }
                    }
                }
            });
>>>>>>> Stashed changes
    }

    pub fn apply_action(&mut self, scene: &mut Scene) {
        let actions = std::mem::take(&mut self.actions);

        for action in actions {
            match action {
                Action::Select(id) => self.selected = Some(id),
                Action::Reparent { id, to } => {
                    // Explorer hierarchy is rendered from `childrens`, so update
                    // that relationship as well as the node's parent field.
                    let target_exists = to.as_ref().is_none_or(|parent_id| {
                        parent_id.0 != id.0
                            && scene.nodes.iter().any(|node| node.id.0 == parent_id.0)
                    });
                    let node_exists = scene.nodes.iter().any(|node| node.id.0 == id.0);

                    if node_exists && target_exists {
                        for parent in &mut scene.nodes {
                            parent.childrens.retain(|child_id| child_id.0 != id.0);
                        }

                        if let Some(parent_id) = to.as_ref() {
                            if let Some(parent) = scene.nodes.iter_mut()
                                .find(|node| node.id.0 == parent_id.0)
                            {
                                parent.childrens.push(id.clone());
                            }
                        }

                        if let Some(node) = scene.nodes.iter_mut().find(|node| node.id.0 == id.0) {
                            node.set_parent(to);
                        }
                    }
                },
                Action::ToggleVisible(id) => {
                    let obj = scene.get_object_by_node_id_mut(id);
                    if let Some(obj) = obj {
                        obj.set_visible(!obj.visible);
                    }
                }
            }
        }
=======
    pub fn draw(&mut self, ui: &Ui, scene: &Scene, display: &Display<WindowSurface>) {
        let filter = self.filter.trim().to_lowercase();

        ui.input_text("Filter", &mut self.filter).build();
        let child_ids: HashSet<u64> = scene
            .nodes
            .iter()
            .flat_map(|node| node.childrens.iter().map(|child_id| child_id.0))
            .collect();
        let node_ids: Vec<NodeId> = scene
            .nodes
            .iter()
            .filter(|node| !child_ids.contains(&node.id.0))
            .map(|node| node.id.clone())
            .collect();

        for node_id in node_ids {
            self.draw_node(ui, node_id, scene, &filter, display);
        }

        self.draw_root_drop_zone(ui, scene);
    }

    pub fn take_actions(&mut self) -> Vec<SceneAction> {
        std::mem::take(&mut self.actions)
>>>>>>> Stashed changes
    }

    fn draw_node(&mut self, ui: &mut Ui, node: &BaseNode, scene: &mut Scene, filter: &str) {
        if !self.node_matches_filter(node, scene, filter) { return; }
        let is_selected = self.selected.as_ref().map(|id| id.0) == Some(node.id.0);
        
        let node = node.clone();
        let node_id = node.id.clone();

        let state_id = ui.make_persistent_id(("explorer_node", node.id.0));
        let state = CollapsingState::load_with_default_open(ui.ctx(), state_id, true);
        let has_children = !node.childrens.is_empty();
        let node_actions = std::cell::RefCell::new(Vec::new());

        let mut header = |ui: &mut Ui| {
            ui.horizontal(|ui| {
                if ui.small_button("V").clicked() {
                    node_actions.borrow_mut().push(Action::ToggleVisible(node_id.clone()));
                }

                let label = node.name.clone();
                let drag = ui.dnd_drag_source(
                    egui::Id::new(("drag", node.id.0)), node_id.clone(), |ui| {
                        let response = ui.selectable_label(is_selected, &label);
                        if response.clicked() {
                            node_actions.borrow_mut().push(Action::Select(node_id.clone()));
                        }
                        if let Some(payload) = response.dnd_release_payload::<NodeId>() {
                            if payload.0 != node_id.0 {
                                node_actions.borrow_mut().push(Action::Reparent {
                                    id: payload.as_ref().clone(),
                                    to: Some(node_id.clone()),
                                });
                            }
                        }
                    },
                );
            });
        };

        if has_children {
            state
                .show_header(ui, header)
                .body(|ui| {
                    ui.indent(("explorer_children", node.id.0), |ui| {
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            for child_id in &node.childrens {
                                if let Some(child) = scene.get_node_by_node_id(child_id.clone()) {
                                    self.draw_node(ui, &child, scene, filter);
                                }
                            }
                        });
                    });
                });
        } else {
            header(ui);
        }
        self.actions.extend(node_actions.borrow_mut().drain(..));
    }

    pub fn draw(&mut self, ctx: &Context, scene: &mut Scene) {
        egui::SidePanel::left("Explorer").resizable(true).default_width(260.0).width_range(190.0..=420.0).show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("Scene");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak(format!("{} objects", scene.objects.len()));
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Filter by name")
                        .desired_width(ui.available_width() - 26.0),
                );
                if !self.filter.is_empty() && ui.small_button("x").clicked() {
                    self.filter.clear();
                }
            });
            let filter = self.filter.trim().to_lowercase();
            ui.add_space(6.0);
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                let roots: Vec<_> = scene.nodes.iter()
                    .filter(|node| !scene.nodes.iter().any(|parent| {
                        parent.childrens.iter().any(|child_id| child_id.0 == node.id.0)
                    }))
                    .cloned()
                    .collect();
                let mut rendered = std::collections::HashSet::new();
                for node in roots {
                    if rendered.insert(node.id.0) {
                        self.draw_node(ui, &node, scene, &filter);
                    }
                }

                // Зона "бросить в корень": перетащили сюда — узел становится корневым.
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 24.0),
                    Sense::hover(),
                );
                if resp.dnd_hover_payload::<NodeId>().is_some() {
                    ui.painter().rect_stroke(rect, 2.0, (1.0, egui::Color32::LIGHT_BLUE), egui::StrokeKind::Middle);
                }
                if let Some(p) = resp.dnd_release_payload::<NodeId>() {
                    self.actions.push(Action::Reparent { id: p.as_ref().clone(), to: None });
                }
            });
        });
        self.apply_action(scene);
    }
}
