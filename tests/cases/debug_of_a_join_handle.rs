//! A derived `Debug` over a `JoinHandle`, as async-rs's `TTask`: std shows its own insides there, so it is a gap,
//! and the type is there for all else.
//@ gap: Debug of std::JoinHandle
use std::thread::JoinHandle;

#[derive(Debug)]
pub struct Task {
    handle: Option<JoinHandle<u32>>,
    id: u32,
}

impl Task {
    fn join(&mut self) -> Option<u32> {
        self.handle.take().and_then(|h| h.join().ok())
    }
}

pub fn run() -> String {
    let mut task = Task { handle: Some(std::thread::spawn(|| 7)), id: 4 };
    format!("{:?} {:?} {}", task.join(), task.join(), task.id)
}
