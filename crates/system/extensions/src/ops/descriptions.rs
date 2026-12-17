use accesskit::{
    ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Node, NodeId, Role,
    TreeId, TreeInfo, TreeUpdate,
};
use accesskit_unix::Adapter;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const ROOT: NodeId = NodeId(0);

#[derive(Clone, Default)]
struct Labels(Arc<Mutex<BTreeMap<u64, String>>>);

impl Labels {
    fn tree(&self) -> TreeUpdate {
        let labels = self.0.lock().expect("sprite labels");
        let mut root = Node::new(Role::Window);
        root.set_label("Roof");
        let mut nodes = Vec::with_capacity(labels.len() + 1);
        for (&id, label) in labels.iter() {
            let mut image = Node::new(Role::Image);
            image.set_label(label.as_str());
            root.push_child(NodeId(id));
            nodes.push((NodeId(id), image));
        }
        nodes.push((ROOT, root));
        TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(ROOT)),
            tree_id: TreeId::ROOT,
            focus: ROOT,
        }
    }
}

impl ActivationHandler for Labels {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(self.tree())
    }
}

struct ReadOnly;

impl ActionHandler for ReadOnly {
    fn do_action(&mut self, _: ActionRequest) {}
}

impl DeactivationHandler for ReadOnly {
    fn deactivate_accessibility(&mut self) {}
}

#[derive(Default)]
pub(super) struct Descriptions {
    labels: Labels,
    adapter: Option<Adapter>,
}

impl Descriptions {
    pub(super) fn describe(&mut self, id: u64, label: String) {
        let mut labels = self.labels.0.lock().expect("sprite labels");
        if label.is_empty() {
            labels.remove(&id);
        } else {
            labels.insert(id, label);
        }
        if labels.is_empty() {
            drop(labels);
            self.adapter = None;
            return;
        }
        drop(labels);
        self.adapter
            .get_or_insert_with(|| Adapter::new(self.labels.clone(), ReadOnly, ReadOnly))
            .update_if_active(|| self.labels.tree());
    }
}
