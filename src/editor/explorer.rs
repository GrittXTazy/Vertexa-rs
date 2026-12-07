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
}

impl Explorer {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            selected: None,
            filter: String::new(),
        }
    }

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

        filter.is_empty()
            || node.name.to_lowercase().contains(filter)
            || node.childrens.iter().any(|child_id| {
                scene
                    .get_node_by_node_id(child_id.clone())
                    .is_some_and(|child| self.node_matches_filter(&child, scene, filter, visited))
            })
    }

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

        ui.small_button(if is_visible { "V" } else { "H" });
        if ui.is_item_clicked() {
            self.actions
                .push(SceneAction::SetVisible(obj.id.clone(), !is_visible));
        }
        ui.same_line();

        let icon = if node.childrens.is_empty() { "▢" } else { "◈" };
        let label = format!("{icon} {}###node-{}", node.name, node.id.0);
        let mut flags = TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW;

        if is_selected {
            flags |= TreeNodeFlags::SELECTED;
        }
        if node.childrens.is_empty() {
            flags |= TreeNodeFlags::LEAF | TreeNodeFlags::NO_TREE_PUSH_ON_OPEN;
        }

        let token = ui.tree_node_config(label).flags(flags).push();

        if ui.is_item_clicked() && scene.get_object_by_node_id(node.id.clone()).is_some() {
            self.actions.push(SceneAction::SelectObejct(obj.id.clone()));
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
    }
}