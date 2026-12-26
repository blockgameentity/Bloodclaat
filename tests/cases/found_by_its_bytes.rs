//! A map whose keys are looked up by the bytes they lend (`Borrow<[u8]>`), as regex-automata's cache of states.
use std::borrow::Borrow;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct State(Arc<[u8]>);

impl Borrow<[u8]> for State {
    fn borrow(&self) -> &[u8] {
        &self.0
    }
}

pub struct Builder(Vec<u8>);

impl Builder {
    fn to_state(&self) -> State {
        State(Arc::from(&*self.0))
    }
    fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

pub struct Runner {
    cache: HashMap<State, u32>,
    states: Vec<State>,
}

impl Runner {
    fn maybe_add(&mut self, b: Builder) -> (u32, bool) {
        if let Some(&id) = self.cache.get(b.as_bytes()) {
            return (id, false);
        }
        let s = b.to_state();
        let id = self.states.len() as u32;
        self.states.push(s.clone());
        self.cache.insert(s, id);
        (id, true)
    }
}

pub fn run() -> String {
    let mut r = Runner { cache: HashMap::new(), states: vec![] };
    let a = r.maybe_add(Builder(vec![1, 2]));
    let b = r.maybe_add(Builder(vec![3]));
    let c = r.maybe_add(Builder(vec![1, 2]));
    format!("{a:?} {b:?} {c:?} {:?} {}", r.states, r.cache.contains_key(&[3u8][..]))
}
