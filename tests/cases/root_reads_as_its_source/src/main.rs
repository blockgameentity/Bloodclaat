//@ file-has: main.blood fn count
//@ file-has: main.blood pub fn main() -> u8
//@ file-has: main.blood pub struct Loud
//@ file-lacks: main.blood layer Globals
//@ file-lacks: main.blood fn cells_open
//@ file-lacks: main.blood layer Spawner
//@ file-lacks: main.blood enum Dyn
//@ file-has: main.shared.blood enum Dyn
//@ file-lacks: main.shared.blood layer
//@ file-has: main.state.blood layer Globals
//@ file-has: main.state.blood layer Spawner
//@ file-lacks: main.state.blood fn count
// What a program has beside its source stands in files beside the root's: the enums for `dyn` and boxed closures, calls through
// pointers, statics, cells and threads.
use std::cell::RefCell;
use std::fmt::{self, Display};
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

static SEEN: Mutex<Vec<u64>> = Mutex::new(Vec::new());

struct Loud(String);

impl Display for Loud {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}!", self.0.to_uppercase())
    }
}

fn count(n: u64) -> u64 {
    SEEN.lock().unwrap().push(n);
    n + 1
}

fn twice(n: u64) -> u64 {
    n * 2
}

fn say(what: &dyn Display) -> String {
    format!("<{what}>")
}

fn main() {
    let steps: Vec<fn(u64) -> u64> = vec![count, twice, count];
    let total = steps.iter().fold(3, |n, step| step(n));
    let add = 5;
    let kept: Vec<Box<dyn Fn(u64) -> u64>> = vec![Box::new(move |n| n + add), Box::new(|n| n * n)];
    let other = thread::spawn(|| count(40)).join().unwrap();
    let held = Rc::new(RefCell::new(vec![total]));
    let same = Rc::clone(&held);
    for f in &kept {
        same.borrow_mut().push(f(other));
    }
    println!("{:?} {:?}", held.borrow(), SEEN.lock().unwrap());
    println!("{} {} {}", say(&"one"), say(&2), say(&Loud("three".to_string())));
}
