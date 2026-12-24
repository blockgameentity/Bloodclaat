//! A closure parameter that its function stores takes the `dyn Fn` enum; a renamed one stays a
//! closure, and what it captured is still written.

use std::collections::VecDeque;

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

pub fn run() -> String {
    let base = 10;
    let teller = Teller::new(Box::new(move |n| format!("t{}", n + base)));
    let mut queue = Queue { front: VecDeque::new() };
    queue.push_front(Box::new(|n| format!("a{n}")));
    queue.push_front(Box::new(move |n| format!("b{}", n * base)));
    let kept = some(Box::new(|n| n.to_string()));
    let held = later(Box::new(|n| format!("h{n}")));
    let mut count = 0;
    let got = renamed(|| {
        count += 1;
        count
    });
    format!(
        "{} {} {} {} {got} {count}",
        teller.say(1),
        queue.run(),
        kept.map(|job| job(5)).unwrap_or_default(),
        held.say(2),
    )
}
