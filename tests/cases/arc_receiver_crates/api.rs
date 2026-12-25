use std::sync::Arc;

pub trait Obj {
    fn event(self: Arc<Self>, msg: u32);
    fn name(&self) -> String;
}

/// A trait whose implementers have nothing to drop, so its `Arc` is a copy.
pub trait Plainly {
    fn request(self: Arc<Self>, msg: u32) -> u32;
}

pub fn send(o: &Arc<dyn Obj>, msg: u32) {
    o.clone().event(msg);
}

pub fn ask(p: Arc<dyn Plainly>, msg: u32) -> u32 {
    p.request(msg)
}
