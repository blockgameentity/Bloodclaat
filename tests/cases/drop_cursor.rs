//! A `vec::IntoIter` held in a struct ends the items nobody took from it, from either end, and
//! those that were taken end where their taker does.

use std::sync::Arc;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder {
    rest: std::vec::IntoIter<Arc<Noisy>>,
}

fn holder(base: u32) -> Holder {
    let list: Vec<Arc<Noisy>> = (1..=5).map(|i| Arc::new(Noisy(base + i))).collect();
    Holder { rest: list.into_iter() }
}

fn front() {
    let mut h = holder(10);
    let first = h.rest.next();
    println!("took {}", first.is_some());
    drop(first);
    println!("one gone");
    let second = h.rest.next();
    println!("took {}", second.is_some());
    println!("leaving with {}", h.rest.len());
}

fn back() {
    let mut h = holder(20);
    let last = h.rest.next_back();
    let first = h.rest.next();
    println!("left {}", h.rest.len());
    drop(last);
    println!("between");
    drop(first);
}

fn outlives() -> Option<Arc<Noisy>> {
    let mut h = holder(30);
    h.rest.next()
}

fn check(n: u32) -> Result<(), String> {
    if n == 0 {
        return Err("stopped".to_string());
    }
    Ok(())
}

fn early(stop: bool) -> Result<(), String> {
    let mut h = holder(40);
    let _first = h.rest.next();
    if stop {
        check(0)?;
    }
    println!("went on");
    Ok(())
}

fn taker(mut rest: std::vec::IntoIter<Arc<Noisy>>) -> Option<Arc<Noisy>> {
    let one = rest.next();
    println!("inside {}", rest.len());
    one
}

fn moved() {
    let h = holder(50);
    let one = taker(h.rest);
    println!("back with {}", one.is_some());
}

fn broken() {
    let mut h = holder(60);
    let mut kept = Vec::new();
    let last = h.rest.next_back();
    while let Some(item) = h.rest.next() {
        kept.push(item);
        if kept.len() == 2 {
            break;
        }
    }
    println!("kept {} left {}", kept.len(), h.rest.len());
    drop(h);
    println!("cursor gone {}", last.is_some());
}

fn main() {
    front();
    println!("back");
    back();
    println!("outlives");
    let kept = outlives();
    println!("kept {}", kept.is_some());
    drop(kept);
    println!("early {}", early(true).is_err());
    println!("late {}", early(false).is_ok());
    println!("moved");
    moved();
    println!("broken");
    broken();
    println!("end");
}
