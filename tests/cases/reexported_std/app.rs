//! A standard type that rustc names by a dependency's re-export of it is that type.
use shim::held::Mutex;
use shim::Arc;
use std::os::fd::OwnedFd;

struct Shared {
    seen: Arc<Mutex<u32>>,
    name: Arc<String>,
}

fn open() -> Option<shim::fd::OwnedFd> {
    None
}

pub fn run() -> String {
    let a = Shared { seen: Arc::new(Mutex::new(1)), name: Arc::new("one".to_string()) };
    let b = Arc::clone(&a.seen);
    *b.lock().unwrap() += 1;
    let fd: Option<OwnedFd> = open();
    let n = *a.seen.lock().unwrap();
    format!("{n} {} {} {}", a.name.len(), Arc::strong_count(&a.seen), fd.is_none())
}
