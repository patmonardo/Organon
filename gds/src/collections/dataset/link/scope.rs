//! FlowQuery RelationshipScope: uniqueness claims within one MATCH.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct State {
    members: HashMap<usize, bool>,
    used: HashSet<String>,
}

/// Cloned handles share one MATCH scope. A Link clone denotes the same member;
/// separately constructed Links register separately, as separate FQ AST nodes.
#[derive(Clone, Default)]
pub struct LinkScope {
    state: Arc<Mutex<State>>,
}
impl LinkScope {
    pub(crate) fn register(&self, member: usize, multi_hop: bool) {
        self.state
            .lock()
            .expect("LinkScope lock")
            .members
            .insert(member, multi_hop);
    }
    pub fn enforced(&self) -> bool {
        let state = self.state.lock().expect("LinkScope lock");
        state.members.len() > 1 || state.members.values().any(|multi| *multi)
    }
    pub(crate) fn is_claimed(&self, key: &str) -> bool {
        self.state
            .lock()
            .expect("LinkScope lock")
            .used
            .contains(key)
    }
    pub fn claim(&self, key: &str) -> bool {
        self.state
            .lock()
            .expect("LinkScope lock")
            .used
            .insert(key.to_owned())
    }
    pub fn release(&self, key: &str) {
        self.state.lock().expect("LinkScope lock").used.remove(key);
    }
}
