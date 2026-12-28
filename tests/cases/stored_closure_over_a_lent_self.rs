// A boxed closure over `&self`, whose value has handles to end, as the identity futures of the AWS SDK: the owner keeps its own.
use std::sync::{Arc, Mutex};

struct Provider {
    name: String,
    asked: Arc<Mutex<Vec<u32>>>,
}

struct Later<'a> {
    run: Option<Box<dyn FnOnce() -> String + 'a>>,
}

impl<'a> Later<'a> {
    fn new(run: impl FnOnce() -> String + 'a) -> Self {
        Later { run: Some(Box::new(run)) }
    }
    fn wait(mut self) -> String {
        (self.run.take().unwrap())()
    }
}

trait Resolve {
    fn resolve<'a>(&'a self, n: u32) -> Later<'a>;
}

impl Provider {
    fn provide(&self, n: u32) -> String {
        self.asked.lock().unwrap().push(n);
        format!("{} {n}", self.name)
    }
}

impl Resolve for Provider {
    fn resolve<'a>(&'a self, n: u32) -> Later<'a> {
        Later::new(move || self.provide(n))
    }
}

struct Told(Arc<Mutex<Vec<u32>>>);

impl Drop for Told {
    fn drop(&mut self) {
        println!("told {}", self.0.lock().unwrap().len());
    }
}

fn counted(own: Told) -> Later<'static> {
    Later { run: Some(Box::new(move || format!("asked {}", own.0.lock().unwrap().len()))) }
}

fn main() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let p = Provider { name: "p".to_string(), asked: asked.clone() };
    println!("{}", p.resolve(1).wait());
    let never = p.resolve(2);
    drop(never);
    println!("{}", p.resolve(3).wait());
    println!("{:?}", asked.lock().unwrap());
    // One of the same kind that holds a value with a `Drop` of its own has every other end what it holds.
    println!("{}", counted(Told(asked.clone())).wait());
    drop(counted(Told(asked.clone())));
    println!("{}", Arc::strong_count(&asked));
    drop(p);
    println!("{}", Arc::strong_count(&asked));
}
