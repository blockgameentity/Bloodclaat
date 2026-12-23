use std::sync::{Arc, Mutex, MutexGuard};
use std::sync::atomic::{AtomicBool, Ordering};


struct Port { tasks: Mutex<Vec<u32>>, delayed: Mutex<Vec<u32>>, done: Mutex<bool> }
struct State(Mutex<(Option<u32>, u32)>);
struct Obj { position: Mutex<[f32; 3]> }

pub fn run() -> String {
    let port = Arc::new(Port { tasks: Mutex::new(vec![1, 2]), delayed: Mutex::new(vec![3]), done: Mutex::new(true) });
    let pending: Vec<u32> = port.tasks.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
    let delayed = std::mem::take(&mut *port.delayed.lock().unwrap_or_else(|e| e.into_inner()));
    let over = *port.done.lock().unwrap_or_else(|e| e.into_inner());
    let state = State(Mutex::new((Some(4), 0)));
    let work = state.0.lock().unwrap().0.take();
    let obj = Arc::new(Obj { position: Mutex::new([0.0, 0.0, -1.0]) });
    let pos = *obj.position.lock().unwrap();
    format!("{pending:?} {delayed:?} {over} {work:?} {:?} {}", pos, port.tasks.lock().unwrap_or_else(|e| e.into_inner()).len())
}
