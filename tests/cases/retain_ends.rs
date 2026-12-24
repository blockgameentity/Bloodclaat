// `retain` ends each item it rejects before it tests the next, as `tracing` prunes dead `Weak`s.

use std::sync::{Arc, Weak};

struct Loud(u32, Arc<std::sync::Mutex<Vec<String>>>);

impl Drop for Loud {
    fn drop(&mut self) {
        self.1.lock().unwrap().push(format!("end {}", self.0));
    }
}

trait Sink {
    fn id(&self) -> u32;
}

struct Plain(u32);

impl Sink for Plain {
    fn id(&self) -> u32 {
        self.0
    }
}

struct Holder {
    weak: Vec<Weak<dyn Sink>>,
}

pub fn run() -> String {
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut all: Vec<Loud> = (0..6).map(|n| Loud(n, log.clone())).collect();
    all.retain(|loud| {
        loud.1.lock().unwrap().push(format!("test {}", loud.0));
        loud.0 % 3 == 0
    });
    let kept: Vec<u32> = all.iter().map(|loud| loud.0).collect();
    let seen = log.lock().unwrap().join(", ");

    let one: Arc<dyn Sink> = Arc::new(Plain(1));
    let two: Arc<dyn Sink> = Arc::new(Plain(2));
    let mut holder = Holder { weak: vec![Arc::downgrade(&one), Arc::downgrade(&two), Arc::downgrade(&one)] };
    drop(two);
    holder.weak.retain(|weak| weak.upgrade().is_some());
    let left: Vec<u32> = holder.weak.iter().filter_map(|weak| weak.upgrade()).map(|sink| sink.id()).collect();
    format!("{seen}\n{kept:?} {left:?} {}", Arc::weak_count(&one))
}
