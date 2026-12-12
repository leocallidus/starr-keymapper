//! AT-SPI semantics for the controls presented in the task's current frame.
use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live, Node,
    NodeId, Rect as Bounds, Role, Tree, TreeId, TreeUpdate,
};
use accesskit_unix::Adapter;
use starr_core::msg;
use std::{
    os::unix::net::UnixDatagram,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, SyncSender},
    },
};

use super::{
    starr_editor::{BADGE, Command},
    starr_overlay::{Frame, Rect},
};

const WINDOW: NodeId = NodeId(0);
const STATUS: NodeId = NodeId(1);

struct Activate(Arc<Mutex<Option<TreeUpdate>>>);

impl ActivationHandler for Activate {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.lock().unwrap().clone()
    }
}

struct Actions {
    inbox: SyncSender<ActionRequest>,
    wake: UnixDatagram,
}

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if matches!(request.action, Action::Click | Action::Focus)
            && request.target_tree == TreeId::ROOT
            && self.inbox.try_send(request).is_ok()
        {
            let _ = self.wake.send(&[1]);
        }
    }
}

struct Deactivate;

impl DeactivationHandler for Deactivate {
    fn deactivate_accessibility(&mut self) {}
}

pub struct Accessible {
    adapter: Adapter,
    snapshot: Arc<Mutex<Option<TreeUpdate>>>,
    inbox: Receiver<ActionRequest>,
    buttons: Vec<(Rect, String, Command)>,
    ids: Vec<NodeId>,
    next_id: u64,
    status: String,
    focus: Option<usize>,
    focused: bool,
}

impl Accessible {
    pub fn new(wake: UnixDatagram) -> Self {
        let snapshot = Arc::new(Mutex::new(None));
        let (send, inbox) = mpsc::sync_channel(16);
        let adapter = Adapter::new(
            Activate(snapshot.clone()),
            Actions { inbox: send, wake },
            Deactivate,
        );
        Self {
            adapter,
            snapshot,
            inbox,
            buttons: Vec::new(),
            ids: Vec::new(),
            next_id: 2,
            status: String::new(),
            focus: None,
            focused: false,
        }
    }

    pub fn update(&mut self, frame: &Frame, focused: bool, drawn: bool) {
        if self.focused != focused {
            self.focused = focused;
            self.adapter.update_window_focus_state(focused);
        }
        if !drawn && self.snapshot.lock().unwrap().is_some() {
            return;
        }
        let buttons = if frame.editing {
            frame
                .semantic_buttons()
                .map(|(rect, title, action)| (rect, title.to_owned(), action.clone()))
                .collect()
        } else {
            vec![(BADGE, msg::OPEN_EDITOR.get().into(), Command::Open)]
        };
        let buttons_changed = buttons != self.buttons;
        if !buttons_changed && self.status == frame.status && self.focus == frame.focus {
            return;
        }
        if buttons_changed {
            self.buttons = buttons;
            self.ids = self
                .buttons
                .iter()
                .map(|_| {
                    let id = NodeId(self.next_id);
                    self.next_id += 1;
                    id
                })
                .collect();
        }
        self.status.clone_from(&frame.status);
        self.focus = frame.focus;
        let mut window = Node::new(Role::Window);
        window.set_label(msg::EDITOR_TITLE.get());
        window.set_children(
            [STATUS]
                .into_iter()
                .chain(self.ids.iter().copied())
                .collect::<Vec<_>>(),
        );
        let mut status = Node::new(Role::Status);
        status.set_label(self.status.as_str());
        status.set_live(Live::Polite);
        let nodes = self
            .buttons
            .iter()
            .zip(&self.ids)
            .map(|((rect, title, _), id)| {
                let mut node = Node::new(Role::Button);
                node.set_label(title.as_str());
                let [x, y, w, h] = rect.0;
                node.set_bounds(Bounds::new(x, y, x + w, y + h));
                node.add_action(Action::Click);
                node.add_action(Action::Focus);
                (*id, node)
            });
        let update = TreeUpdate {
            nodes: [(WINDOW, window), (STATUS, status)]
                .into_iter()
                .chain(nodes)
                .collect(),
            focus: self
                .focus
                .and_then(|i| self.ids.get(i).copied())
                .unwrap_or(WINDOW),
            tree: Some(Tree::new(WINDOW)),
            tree_id: TreeId::ROOT,
        };
        *self.snapshot.lock().unwrap() = Some(update.clone());
        self.adapter.update_if_active(|| update);
    }

    pub fn take_actions(&self) -> impl Iterator<Item = (usize, Command, bool)> + '_ {
        self.inbox.try_iter().filter_map(|request| {
            let i = self.ids.iter().position(|id| *id == request.target_node)?;
            Some((
                i,
                self.buttons[i].2.clone(),
                request.action == Action::Click,
            ))
        })
    }
}
