use crate::{
    editor::{node::{BaseNode, NodeId}, ui::Ui_Handle}, scene::scene::Scene,
};

use imgui::{Condition, DragDropFlags, TreeNodeFlags, Ui, WindowFlags};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub enum Action {
    Select(NodeId),
    Reparent { id: NodeId, to: Option<NodeId> },
    ToggleVisible(NodeId),
}

#[derive(Debug, Clone)]
pub struct Explorer {
    pub visible: bool,
    pub filter: String,
    actions: Vec<Action>,
}

impl Explorer {
    pub fn new() -> Self {
        Self {
            visible: true,
            filter: String::new(),
            actions: Vec::new(),
        }
    }

    fn node_matches_filter(&self, node: &BaseNode, scene: &Scene, filter: &str, visited: &mut HashSet<u64>) -> bool {
        if !visited.insert(node.id.0) {
            return false;
        }
        filter.is_empty() || node.name.to_lowercase().contains(filter) || node.childrens.iter().any(|child_id| {
            scene.get_node_by_node_id(child_id.clone()).is_some_and(|child| self.node_matches_filter(&child, scene, filter, visited))})
    }

    fn draw_node(&mut self, ui: &Ui, node_id: NodeId, scene: &Scene, filter: &str) {
        let Some(node) = scene.get_node_by_node_id(node_id.clone()) else {
            return;
        };

        let Some(obj) = scene.get_object_by_node_id(node_id.clone()) else {
            return;
        };

        let mut visited = HashSet::new();
        if !self.node_matches_filter(&node, scene, filter, &mut visited) {
            return;
        }

        let is_selected = scene.selected_object.as_ref().is_some_and(|selected| selected == &obj.id);
        let is_visible = scene.objects.iter().find(|object| object.node_id.0 == node.id.0).is_some_and(|object| object.visible);
        ui.small_button(if is_visible { "V" } else { "H" });
        if ui.is_item_clicked() {
            self.actions.push(Action::ToggleVisible(node.id.clone()));
        }
        ui.same_line();

        let icon = if node.childrens.is_empty() {
            "▢"
        } else {
            "◈"
        };
        let label = format!("{icon} {}###node-{}", node.name, node.id.0);
        let mut flags = TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW;
        if is_selected {
            flags |= TreeNodeFlags::SELECTED;
        }
        if node.childrens.is_empty() {
            flags |= TreeNodeFlags::LEAF | TreeNodeFlags::NO_TREE_PUSH_ON_OPEN;
        }
        let token = ui.tree_node_config(label).flags(flags).push();
        if ui.is_item_clicked()
            && scene.get_object_by_node_id(node.id.clone()).is_some()
        {
            self.actions.push(Action::Select(node.id.clone()));
        }

        if let Some(_popup) = ui.begin_popup_context_item() {
            if ui.menu_item(if is_visible { "Hide" } else { "Show" }) {
                self.actions.push(Action::ToggleVisible(node.id.clone()));
            }
        }

        if let Some(source) = ui.drag_drop_source_config("SCENE_NODE").begin_payload(node.id.0) {
            ui.text(format!("Moving {}", node.name));
            source.end();
        }
        if let Some(target) = ui.drag_drop_target() {
            if let Some(Ok(payload)) =
                target.accept_payload::<u64, _>("SCENE_NODE", DragDropFlags::empty()) {
                if payload.delivery && payload.data != node.id.0 {
                    self.actions.push(Action::Reparent {
                        id: NodeId(payload.data),
                        to: Some(node.id.clone()),
                    });
                }
            }
            target.pop();
        }

        if let Some(_token) = token {
            for child_id in &node.childrens {
                self.draw_node(ui, child_id.clone(), scene, filter);
            }
        }
    }

    fn draw_root_drop_zone(&mut self, ui: &Ui) {
        ui.button("Drop here to move to root");
        if let Some(target) = ui.drag_drop_target() {
            if let Some(Ok(payload)) =
                target.accept_payload::<u64, _>("SCENE_NODE", DragDropFlags::empty())
            {
                if payload.delivery {
                    self.actions.push(Action::Reparent {
                        id: NodeId(payload.data),
                        to: None,
                    });
                }
            }
            target.pop();
        }
    }

    pub fn draw(&mut self, ui: &Ui, scene: &Scene, ui_handle: &Ui_Handle) {
        let filter = self.filter.trim().to_lowercase();
        let roots: Vec<_> = scene.nodes.iter().filter(|node| {
            !scene.nodes.iter().any(|parent| {
                parent.childrens.iter().any(|child_id| child_id.0 == node.id.0)
            }
        )}).map(|node| node.id.clone()).collect();
        
        ui.window("Explorer").size([260.0, 620.0], Condition::FirstUseEver).position([0.0, 20.0], Condition::FirstUseEver).flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_MOVE).build(|| {
            if let Some(_tab_bar) = ui.tab_bar("##explorer-tabs") {
                if let Some(_tab_item) = ui.tab_item("Explorer") {
                    ui.text(format!("Scene  |  {} objects", scene.objects.len()));
                    ui.input_text("##scene-filter", &mut self.filter)
                        .hint("Filter by name")
                        .build();
                    ui.separator();

                    for root in &roots {
                        self.draw_node(ui, root.clone(), scene, &filter);
                    }
                    self.draw_root_drop_zone(ui);
                }
                if let Some(_tab_item) = ui.tab_item("Windows") {
                    for v in &ui_handle.some_windows {
                        if !v.visible { continue; }

                        (v.content)(ui, scene);
                    }
                }
            }
        });
    }

    pub fn apply_action(&mut self, scene: &mut Scene) {
        let actions = std::mem::take(&mut self.actions);

        for action in actions {
            match action {
                Action::Select(id) => scene.set_selected_object(Some(id)),
                Action::Reparent { id, to } => {
                    let target_exists = to.as_ref().is_none_or(|parent_id| {
                        parent_id.0 != id.0
                            && scene.nodes.iter().any(|node| node.id.0 == parent_id.0)
                    });
                    let node_exists = scene.nodes.iter().any(|node| node.id.0 == id.0);

                    if node_exists && target_exists {
                        let mut ancestor = to.clone();
                        let mut visited = HashSet::new();
                        let mut creates_cycle = false;
                        while let Some(parent_id) = ancestor {
                            if parent_id.0 == id.0 || !visited.insert(parent_id.0) {
                                creates_cycle = true;
                                break;
                            }
                            ancestor = scene
                                .nodes
                                .iter()
                                .find(|node| node.id.0 == parent_id.0)
                                .and_then(|node| node.parent.clone());
                        }

                        if !creates_cycle {
                            for parent in &mut scene.nodes {
                                parent.childrens.retain(|child_id| child_id.0 != id.0);
                            }

                            if let Some(parent_id) = to.as_ref() {
                                if let Some(parent) =
                                    scene.nodes.iter_mut().find(|node| node.id.0 == parent_id.0)
                                {
                                    if !parent.childrens.iter().any(|child| child.0 == id.0) {
                                        parent.childrens.push(id.clone());
                                    }
                                }
                            }

                            if let Some(node) =
                                scene.nodes.iter_mut().find(|node| node.id.0 == id.0)
                            {
                                node.set_parent(to);
                            }
                        }
                    }
                }
                Action::ToggleVisible(id) => {
                    if let Some(object) = scene.get_object_by_node_id_mut(id) {
                        object.set_visible(!object.visible);
                    }
                }
            }
        }
    }
}
