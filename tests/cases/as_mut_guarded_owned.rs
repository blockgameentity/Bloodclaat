// `as_mut()?` behind a lock on a value with drop work: it is moved out and back, so nothing is
// ended twice or lost, and what is replaced through the reference ends there.
use std::sync::Mutex;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Cache {
    held: Vec<Noisy>,
    hits: u32,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

fn add(name: &'static str) -> Option<usize> {
    let mut guard = CACHE.lock().unwrap();
    let cache = guard.as_mut()?;
    cache.held.push(Noisy(name));
    if cache.held.len() > 2 {
        cache.held.remove(0);
        return None;
    }
    cache.hits += 1;
    Some(cache.held.len())
}

fn reset(name: &'static str) -> Option<u32> {
    let mut guard = CACHE.lock().unwrap();
    let cache = guard.as_mut()?;
    let hits = cache.hits;
    *cache = Cache { held: vec![Noisy(name)], hits: 0 };
    Some(hits)
}

fn main() {
    println!("{:?}", add("a"));
    *CACHE.lock().unwrap() = Some(Cache { held: Vec::new(), hits: 0 });
    println!("{:?}", add("b"));
    println!("{:?}", add("c"));
    println!("{:?}", add("d"));
    println!("{:?}", reset("e"));
    println!("{:?}", add("f"));
    *CACHE.lock().unwrap() = None;
    println!("end");
}
