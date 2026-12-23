//! Closures and functions kept in values: `Box<dyn Fn>` in fields, collections and results.

mod jobs {
    #[derive(Clone)]
    pub struct Point {
        pub x: u32,
        pub label: String,
    }

    pub type Job = Box<dyn Fn(u32) -> u32 + Send>;

    pub fn adder(by: u32) -> Job {
        Box::new(move |v| v + by)
    }

    pub fn labelled(p: Point) -> Box<dyn Fn(&str) -> String> {
        Box::new(move |prefix| format!("{prefix}:{}={}", p.label, p.x))
    }
}

use jobs::{Job, Point};

struct Queue {
    jobs: Vec<Job>,
    report: Option<Box<dyn Fn(u32) -> String>>,
    last: Box<dyn FnOnce(u32) -> Vec<u32>>,
}

fn twice(v: u32) -> u32 {
    v * 2
}

impl Queue {
    fn drain(&self, start: u32) -> u32 {
        let mut v = start;
        for job in &self.jobs {
            v = job(v);
        }
        v
    }
}

fn through(f: &dyn Fn(u32) -> u32, v: u32) -> u32 {
    f(f(v))
}

pub fn run() -> String {
    let name = String::from("n");
    let kept = vec![7u32, 8];
    let q = Queue {
        jobs: vec![jobs::adder(1), jobs::adder(10), Box::new(twice)],
        report: Some(Box::new(move |v| format!("{name}{v}"))),
        last: Box::new(move |v| {
            let mut all = kept;
            all.push(v);
            all
        }),
    };
    let v = q.drain(0);
    let shown = match &q.report {
        Some(f) => f(v),
        None => String::new(),
    };
    let doubled = through(&q.jobs[1], 1);
    let mapped = Some(3u32).map(&q.jobs[0]);
    let at = jobs::labelled(Point { x: 4, label: "p".to_string() });
    let done = (q.last)(v);
    format!("{v} {shown} {doubled} {mapped:?} {} {} {done:?}", at("a"), at("b"))
}
