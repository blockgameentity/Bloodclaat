// `as_mut()?` behind a lock: what is written is stored back before the guard is released,
// on every way out.
use std::sync::Mutex;

#[derive(Debug)]
struct Counter {
    seen: u32,
}

static LAST: Mutex<Option<Counter>> = Mutex::new(None);

fn count(by: u32) -> Option<u32> {
    let mut guard = LAST.lock().unwrap();
    let counter = guard.as_mut()?;
    counter.seen += by;
    Some(counter.seen)
}

/// Only the block's last expression reads the owner again.
/// Only the block's last expression reads the owner again.
fn read_back(by: u32) -> Option<u32> {
    let mut guard = LAST.lock().unwrap();
    let counter = guard.as_mut()?;
    counter.seen += by;
    guard.as_ref().map(|c| c.seen)
}

fn limited(by: u32) -> Option<u32> {
    let mut guard = LAST.lock().unwrap();
    let counter = guard.as_mut()?;
    counter.seen += by;
    if counter.seen > 20 {
        return None;
    }
    let odd = (counter.seen % 2 == 1).then_some(counter.seen)?;
    counter.seen += 1;
    Some(odd)
}

fn main() {
    println!("{:?}", count(3));
    *LAST.lock().unwrap() = Some(Counter { seen: 5 });
    println!("{:?}", count(3));
    println!("{:?}", count(4));
    println!("{:?}", read_back(2));
    println!("{:?}", limited(1));
    println!("{:?}", limited(5));
    println!("{:?}", limited(10));
    println!("{}", LAST.lock().unwrap().as_ref().map_or(0, |c| c.seen));
}
