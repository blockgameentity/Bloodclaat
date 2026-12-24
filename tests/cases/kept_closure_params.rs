//! A closure parameter that its function stores takes the `dyn Fn` enum; a renamed one stays a
//! closure, and what it captured is still written.

use std::collections::VecDeque;
use std::sync::mpsc;

type Job = Box<dyn Fn(u32) -> String>;

struct Teller {
    tell: Job,
}

impl Teller {
    fn new(tell: Job) -> Self {
        Teller { tell }
    }

    fn say(&self, n: u32) -> String {
        (self.tell)(n)
    }
}

struct Queue {
    front: VecDeque<Job>,
}

impl Queue {
    fn push_front(&mut self, job: Job) {
        self.front.push_front(job);
    }

    fn run(&mut self) -> String {
        let mut out = String::new();
        while let Some(job) = self.front.pop_front() {
            out.push_str(&job(self.front.len() as u32));
        }
        out
    }
}

fn some(job: Job) -> Option<Job> {
    Some(job)
}

fn later(job: Job) -> Teller {
    let held = job;
    Teller::new(held)
}

fn twice(make: &mut dyn FnMut() -> u32) -> u32 {
    make() + make()
}

fn renamed(make: impl FnMut() -> u32) -> u32 {
    let mut make = make;
    let a = twice(&mut make);
    a * 100 + make()
}

struct Held {
    job: Box<dyn Fn(u32) -> u32>,
}

fn boxed<F: Fn(u32) -> u32 + 'static>(f: F) -> Held {
    Held { job: Box::new(f) }
}

fn pushed(list: &mut Vec<Box<dyn Fn(u32) -> u32>>, f: impl Fn(u32) -> u32 + 'static) {
    list.push(Box::new(f));
}

fn handed(f: impl Fn(u32) -> u32 + 'static) -> Held {
    boxed(f)
}

fn bump(f: impl FnOnce(&mut u64, &mut u64)) -> (u64, u64) {
    let mut f = Some(f);
    let (mut a, mut b) = (1, 2);
    if let Some(f) = f.take() {
        f(&mut a, &mut b);
    }
    (a, b)
}

fn plus(n: u32) -> u32 {
    n + 100
}

/// Run where it stands: `AssertUnwindSafe` stores nothing, so what the closure writes is seen.
fn guarded(f: impl FnOnce()) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
}

fn wrapped(f: impl Fn(u32) -> u32 + 'static) -> Box<dyn Fn(u32) -> u32> {
    Box::new(move |n| f(n) + 1)
}

fn sent(f: Box<dyn Fn() -> u32 + Send>) -> u32 {
    let (tx, rx) = mpsc::channel();
    let _ = tx.send(f);
    let Ok(got) = rx.recv() else { return 0 };
    got()
}

fn spawned(f: impl Fn() -> u32 + Send + 'static) -> u32 {
    std::thread::spawn(move || f()).join().unwrap_or(0)
}

pub fn run() -> String {
    let base = 10;
    let teller = Teller::new(Box::new(move |n| format!("t{}", n + base)));
    let mut queue = Queue { front: VecDeque::new() };
    queue.push_front(Box::new(|n| format!("a{n}")));
    queue.push_front(Box::new(move |n| format!("b{}", n * base)));
    let kept = some(Box::new(|n| n.to_string()));
    let held = later(Box::new(|n| format!("h{n}")));
    let mut count = 0;
    let mut ran = 0;
    guarded(|| ran += 1);
    let got = renamed(|| {
        count += 1;
        count
    });
    let step = 3;
    let mut list = Vec::new();
    pushed(&mut list, move |n| n * step);
    pushed(&mut list, plus);
    let third = handed(move |n| n - step);
    let (a, b) = bump(|_, g| *g = g.saturating_add(40));
    let listed: u32 = list.iter().map(|job| job(10)).sum();
    format!(
        "{} {} {} {} {got} {count} {} {listed} {a} {b} {} {} {} {ran}",
        teller.say(1),
        queue.run(),
        kept.map(|job| job(5)).unwrap_or_default(),
        held.say(2),
        (third.job)(9),
        wrapped(move |n| n * step)(2),
        sent(Box::new(move || step)),
        spawned(move || step + 1),
    )
}
