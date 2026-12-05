<<<<<<< Updated upstream
use egui::accesskit::Node;


#[derive(Debug, Clone)]
=======
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
>>>>>>> Stashed changes
pub struct NodeId(pub u64);

#[derive(Debug, Clone)]
pub struct BaseNode {
    pub id: NodeId,
    pub name: String,
    pub parent: Option<NodeId>,
    pub childrens: Vec<NodeId>,
}

impl BaseNode {
    pub fn new(id: NodeId, name: String) -> Self {
        Self {
            id,
            name,
            parent: None,
            childrens: Vec::new(),
        }
    }

    pub fn set_parent(&mut self, parent: Option<NodeId>) {
        self.parent = parent;
    }
}
