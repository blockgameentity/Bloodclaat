use api::{ask, send, Obj, Plainly};
use std::sync::{Arc, Mutex};

struct Queue {
    items: Vec<(u32, Arc<dyn Obj>)>,
}

struct Data<U> {
    queue: Arc<Mutex<Queue>>,
    udata: U,
}

struct Plain {
    queue: Arc<Mutex<Queue>>,
    seen: u32,
}

struct Dumb;

struct Adds(u32);

impl<U: std::fmt::Debug + 'static> Obj for Data<U> {
    fn event(self: Arc<Self>, msg: u32) {
        self.queue.lock().unwrap().items.push((msg, self.clone()));
    }
    fn name(&self) -> String {
        format!("data {:?}", self.udata)
    }
}

impl Obj for Plain {
    fn event(self: Arc<Self>, msg: u32) {
        let q = self.queue.clone();
        q.lock().unwrap().items.push((msg + self.seen, self));
    }
    fn name(&self) -> String {
        format!("plain {}", self.seen)
    }
}

impl Plainly for Dumb {
    fn request(self: Arc<Self>, msg: u32) -> u32 {
        msg
    }
}

impl Plainly for Adds {
    fn request(self: Arc<Self>, msg: u32) -> u32 {
        msg + self.0
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let queue = Arc::new(Mutex::new(Queue { items: Vec::new() }));
    let a: Arc<dyn Obj> = Arc::new(Data { queue: queue.clone(), udata: 5u32 });
    let b: Arc<dyn Obj> = Arc::new(Plain { queue: queue.clone(), seen: 100 });
    a.clone().event(1);
    send(&b, 2);
    send(&a, 3);
    let taken = std::mem::take(&mut queue.lock().unwrap().items);
    out += &format!("{} {}\n", Arc::strong_count(&a), Arc::strong_count(&b));
    for (m, o) in &taken {
        out += &format!("{m} {}\n", o.name());
    }
    drop(taken);
    out += &format!("{} {} {}\n", Arc::strong_count(&a), Arc::strong_count(&b), Arc::strong_count(&queue));
    let dumb: Arc<dyn Plainly> = Arc::new(Dumb);
    let adds: Arc<dyn Plainly> = Arc::new(Adds(40));
    out += &format!("{} {}\n", ask(dumb.clone(), 7), ask(adds, 2));
    out += &format!("{}\n", dumb.request(9));
    out
}
