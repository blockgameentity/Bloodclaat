//! Function pointers in what the program's lazy and once statics hold: ones that print, that take a
//! lock or start a thread, with arguments and an answer, in an `Option`, and a closure that
//! captures nothing.
use std::sync::{LazyLock, Mutex, OnceLock};

static LOG: Mutex<Vec<u64>> = Mutex::new(Vec::new());

struct Calls {
    say: fn(u64),
    add: fn(u64, u64) -> u64,
    note: Option<fn(u64)>,
    spawn: fn() -> u64,
    twice: fn(u64) -> u64,
    seen: Mutex<u64>,
}

fn say(n: u64) {
    println!("say {n}");
}

fn add(a: u64, b: u64) -> u64 {
    a + b
}

fn note(n: u64) {
    LOG.lock().unwrap().push(n);
}

fn spawn() -> u64 {
    std::thread::spawn(|| 9).join().unwrap()
}

fn calls() -> Calls {
    Calls { say, add, note: Some(note), spawn, twice: |n| n * 2, seen: Mutex::new(0) }
}

static LAZY: LazyLock<Calls> = LazyLock::new(calls);
static ONCE: OnceLock<Calls> = OnceLock::new();

fn run(c: &Calls) {
    (c.say)(1);
    println!("{} {} {}", (c.add)(2, 3), (c.spawn)(), (c.twice)(4));
    if let Some(f) = c.note {
        f(7);
    }
    *c.seen.lock().unwrap() += 1;
}

fn main() {
    run(&LAZY);
    std::thread::spawn(|| run(&LAZY)).join().unwrap();
    run(ONCE.get_or_init(calls));
    run(ONCE.get().unwrap());
    println!("{} {}", *LAZY.seen.lock().unwrap(), *ONCE.get().unwrap().seen.lock().unwrap());
    println!("{:?}", LOG.lock().unwrap());
}
