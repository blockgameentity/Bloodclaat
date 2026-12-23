use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Debug)]
struct Gauge {
    seen: AtomicUsize,
    low: AtomicI64,
    on: AtomicBool,
}

struct Named {
    name: &'static str,
    hits: AtomicUsize,
}

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.name, self.hits.load(Ordering::Relaxed))
    }
}

impl Default for Named {
    fn default() -> Named {
        Named { name: "none", hits: AtomicUsize::new(7) }
    }
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {}
}

#[derive(Debug)]
struct Outer {
    gauge: Gauge,
    list: Vec<Gauge>,
    maybe: Option<Gauge>,
}

#[derive(Debug)]
struct Held {
    value: Arc<u32>,
    noisy: Arc<Wrapped>,
}

#[derive(Debug)]
struct Wrapped {
    n: u32,
}

impl Drop for Wrapped {
    fn drop(&mut self) {
        println!("end of {}", self.n);
    }
}

fn gauge(n: usize) -> Gauge {
    Gauge { seen: AtomicUsize::new(n), low: AtomicI64::new(-4), on: AtomicBool::new(true) }
}

fn main() {
    let outer = Outer { gauge: gauge(1), list: vec![gauge(2), gauge(3)], maybe: Some(gauge(4)) };
    outer.gauge.seen.fetch_add(10, Ordering::Relaxed);
    println!("{outer:?}");
    println!("{:?}", outer.list);
    let named = Named::default();
    named.hits.fetch_add(1, Ordering::Relaxed);
    println!("{named}");
    let held = Held { value: Arc::new(5), noisy: Arc::new(Wrapped { n: Noisy(6).0 }) };
    let again = held.noisy.clone();
    println!("{held:?} {}", again.n);
}
