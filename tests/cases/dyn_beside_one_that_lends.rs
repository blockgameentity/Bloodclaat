//! A type that lends and implements a trait, but is never made a `dyn` of it, as tokio-util's `WaitForCancellationFuture<'a>`
//! beside a boxed `dyn Future`: the `dyn` has no variant for it, so what holds the `dyn` can be put into an `Option`, taken
//! out and stored. One that lends and is made a `dyn` keeps its variant.
use std::collections::HashMap;

pub trait Step {
    fn step(&mut self) -> Option<u32>;
}

pub struct Token {
    left: u32,
}

/// Never a `dyn Step`.
pub struct Waiting<'a> {
    token: &'a Token,
    seen: u32,
}

impl Step for Waiting<'_> {
    fn step(&mut self) -> Option<u32> {
        self.seen += 1;
        if self.seen > self.token.left { None } else { Some(self.seen) }
    }
}

struct Down(u32);

impl Step for Down {
    fn step(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

struct Body {
    steps: Box<dyn Step>,
    name: String,
}

struct Holder {
    body: Option<Body>,
}

impl Holder {
    fn set(&mut self, body: Body) -> Option<Body> {
        self.body.replace(body)
    }
    fn take(&mut self) -> Option<Body> {
        self.body.take()
    }
}

fn all(steps: &mut dyn Step) -> u32 {
    let mut sum = 0;
    while let Some(n) = steps.step() {
        sum += n;
    }
    sum
}

pub trait Shown {
    fn shown(&self) -> String;
}

struct Whole(u32);

/// Lends, and is made a `dyn Shown`.
struct Part<'a> {
    of: &'a [u32],
}

impl Shown for Whole {
    fn shown(&self) -> String {
        format!("whole {}", self.0)
    }
}

impl Shown for Part<'_> {
    fn shown(&self) -> String {
        format!("part {:?}", self.of)
    }
}

fn show(what: &dyn Shown) {
    println!("{}", what.shown());
}

fn main() {
    let mut holder = Holder { body: None };
    println!("{}", holder.set(Body { steps: Box::new(Down(4)), name: "first".to_string() }).is_none());
    let mut old = holder.set(Body { steps: Box::new(Down(3)), name: "second".to_string() }).unwrap();
    println!("{} {}", old.name, all(old.steps.as_mut()));
    let mut kept = HashMap::new();
    if let Some(body) = holder.take() {
        kept.insert(body.name.clone(), body);
    }
    println!("{} {}", holder.take().is_none(), all(kept.get_mut("second").unwrap().steps.as_mut()));
    let token = Token { left: 3 };
    let mut waiting = Waiting { token: &token, seen: 0 };
    let mut sum = 0;
    while let Some(n) = waiting.step() {
        sum += n;
    }
    println!("{sum}");
    let list = [1, 2, 3];
    show(&Whole(5));
    show(&Part { of: &list[1..] });
}
