//! `self: Arc<Self>` on a trait whose `Arc<dyn>` holds nothing to drop: the receiver is the value.
use std::sync::Arc;

trait ObjectData {
    fn event(self: Arc<Self>, step: u32, log: &mut String) -> Option<Arc<dyn ObjectData>>;
    fn destroyed(&self, id: u32) -> String;
}

struct Dumb {
    name: String,
}

struct Counting {
    base: u32,
}

impl ObjectData for Dumb {
    fn event(self: Arc<Self>, step: u32, log: &mut String) -> Option<Arc<dyn ObjectData>> {
        log.push_str(&format!("{} got {}\n", self.name, step));
        None
    }
    fn destroyed(&self, id: u32) -> String {
        format!("{} destroyed {}\n", self.name, id)
    }
}

impl ObjectData for Counting {
    fn event(self: Arc<Self>, step: u32, log: &mut String) -> Option<Arc<dyn ObjectData>> {
        log.push_str(&format!("counting {}\n", self.base + step));
        Some(Arc::new(Counting { base: self.base + step }))
    }
    fn destroyed(&self, id: u32) -> String {
        format!("counting {} destroyed {}\n", self.base, id)
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let list: Vec<Arc<dyn ObjectData>> = vec![Arc::new(Dumb { name: "dumb".to_string() }), Arc::new(Counting { base: 10 })];
    for (i, data) in list.iter().enumerate() {
        out += &data.destroyed(i as u32);
        if let Some(next) = data.clone().event(5, &mut out) {
            out += &next.destroyed(9);
        }
    }
    let direct = Arc::new(Counting { base: 1 });
    if let Some(next) = direct.event(2, &mut out) {
        out += &next.destroyed(3);
    }
    out
}
