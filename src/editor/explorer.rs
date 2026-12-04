use crate::{editor::node::{BaseNode, NodeId}, scene::scene::Scene};
use egui_glium::egui_winit::egui::{self, Context, Sense, Ui, collapsing_header::CollapsingState};

pub enum Action {
    Select(NodeId),
    Reparent{ id: NodeId, to: Option<NodeId>},
    ToggleVisible(NodeId),
}

pub struct Explorer {
    pub filter: String,
    pub selected: Option<NodeId>,
    pub actions: Vec<Action>,
}

impl Explorer {
    pub fn new() -> Self {
        Self {
            filter: String::new(),
            selected: None,
            actions: Vec::new(),
        }
    }

    fn node_matches_filter(&self, node: &BaseNode, scene: &Scene, filter: &str) -> bool {filter.is_empty() || node.name.to_lowercase().contains(filter) || node.childrens.iter().any(|child_id| {
        scene.get_node_by_node_id(child_id.clone()).is_some_and(|child| self.node_matches_filter(&child, scene, filter))})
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
