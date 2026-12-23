// `as_mut().map(..)` and its kin change what the `Option` holds.
struct Queue {
    items: Vec<u32>,
    taken: u32,
}

impl Queue {
    fn take(&mut self) -> u32 {
        self.taken += 1;
        self.items.pop().unwrap_or(0)
    }
}

struct Owner {
    queue: Option<Queue>,
    seen: Option<Vec<u32>>,
}

pub fn run() -> String {
    let mut o = Owner { queue: Some(Queue { items: vec![1, 2, 3], taken: 0 }), seen: Some(Vec::new()) };
    let a = o.queue.as_mut().map(|q| q.take()).unwrap_or_default();
    let b = o.queue.as_mut().and_then(|q| q.items.pop());
    let c = o.seen.as_mut().is_some_and(|s| {
        s.push(7);
        s.len() == 1
    });
    o.seen.as_mut().map(|s| s.push(8));
    let d = o.queue.as_mut().map(Queue::take);
    let mut none: Option<Queue> = None;
    let e = none.as_mut().map(|q| q.take());
    let left = o.queue.as_ref().map(|q| (q.items.len(), q.taken));
    format!("{a} {b:?} {c} {:?} {d:?} {e:?} {left:?}", o.seen)
}
