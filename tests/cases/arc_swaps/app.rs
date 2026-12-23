//! A value that is replaced whole while readers hold what they loaded.
use arc_swap::ArcSwap;
use std::sync::{Arc, LazyLock};

struct Settings {
    name: String,
    level: u32,
}

impl Settings {
    fn shown(&self) -> String {
        format!("{}:{}", self.name, self.level)
    }
}

static RANGES: LazyLock<ArcSwap<Vec<(u64, u64)>>> = LazyLock::new(|| ArcSwap::from_pointee(Vec::new()));

struct Store {
    now: ArcSwap<Settings>,
}

impl Store {
    fn raise(&self) {
        let old = self.now.load();
        self.now.store(Arc::new(Settings { name: old.name.clone(), level: old.level + 1 }));
    }
}

fn owns(at: u64) -> bool {
    RANGES.load().iter().any(|&(start, len)| at >= start && at < start + len)
}

pub fn run() -> String {
    let store = Store { now: ArcSwap::from_pointee(Settings { name: "gpu".to_string(), level: 1 }) };
    let before = store.now.load();
    store.raise();
    store.raise();
    let after: Arc<Settings> = store.now.load_full();
    let was = owns(5);
    RANGES.store(Arc::new(vec![(4, 4)]));
    let held = RANGES.load();
    RANGES.store(Arc::new(Vec::new()));
    format!("{} {} {} {was} {} {} {}", before.shown(), after.level, store.now.load().shown(), owns(5), held.len(), RANGES.load().len())
}
