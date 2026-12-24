// A `&mut self` method through a locked `dyn` writes what the lock holds, not a copy.
use std::sync::{Arc, Mutex};

trait Counter {
    fn add(&mut self) -> u32;
}

struct C(u32);

impl Counter for C {
    fn add(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

fn main() {
    let shared: Arc<Mutex<Box<dyn Counter>>> = Arc::new(Mutex::new(Box::new(C(0))));
    println!("{}", shared.lock().unwrap().add());
    println!("{}", shared.lock().unwrap().add());
    let mut guard = shared.lock().unwrap();
    guard.add();
    println!("{}", guard.add());
}
