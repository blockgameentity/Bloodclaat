//! An `Arc` of a struct over a parameter whose every type changes through `&`: the struct that keeps the `Arc` is
//! written once, and its copies for each type have to find the same value behind it.
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

trait Number: Debug + Send + Sync {
    type T: Copy + Debug;
    fn new(v: Self::T) -> Self;
    fn get(&self) -> Self::T;
    fn add(&self, v: Self::T);
}

#[derive(Debug)]
struct Signed(AtomicI64);

#[derive(Debug)]
struct Real {
    bits: AtomicU64,
}

impl Number for Signed {
    type T = i64;
    fn new(v: i64) -> Self {
        Signed(AtomicI64::new(v))
    }
    fn get(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }
    fn add(&self, v: i64) {
        self.0.fetch_add(v, Ordering::Relaxed);
    }
}

impl Number for Real {
    type T = f64;
    fn new(v: f64) -> Self {
        Real { bits: AtomicU64::new(v.to_bits()) }
    }
    fn get(&self) -> f64 {
        f64::from_bits(self.bits.load(Ordering::Relaxed))
    }
    fn add(&self, v: f64) {
        self.bits.store((self.get() + v).to_bits(), Ordering::Relaxed);
    }
}

struct Value<P: Number> {
    name: String,
    labels: Vec<String>,
    val: P,
}

struct Counter<P: Number> {
    v: Arc<Value<P>>,
}

impl<P: Number> Clone for Counter<P> {
    fn clone(&self) -> Self {
        Self { v: Arc::clone(&self.v) }
    }
}

trait Collector {
    fn collect(&self) -> String;
}

impl<P: Number> Counter<P> {
    fn new<S: AsRef<str>>(name: &str, labels: &[S], start: P::T) -> Result<Self, String> {
        if name.is_empty() {
            return Err("no name".to_string());
        }
        let v = Value { name: name.to_string(), labels: labels.iter().map(|l| l.as_ref().to_string()).collect(), val: P::new(start) };
        Ok(Counter { v: Arc::new(v) })
    }
    fn relabel<S: AsRef<str>>(&self, labels: &[S]) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0..self.v.labels.len() {
            out.push(labels[i].as_ref().to_owned());
        }
        out
    }
    fn inc_by(&self, v: P::T) {
        self.v.val.add(v);
    }
}

impl<P: Number> Collector for Counter<P> {
    fn collect(&self) -> String {
        format!("{}{:?}={:?}", self.v.name, self.v.labels, self.v.val.get())
    }
}

fn main() {
    let jobs = Counter::<Signed>::new("jobs", &["a", "b"], 3).unwrap();
    let same = jobs.clone();
    same.inc_by(4);
    jobs.inc_by(-1);
    let time = Counter::<Real>::new("time", &["c"], 0.5).unwrap();
    let kept = time.clone();
    kept.inc_by(1.25);
    println!("{} {} {}", jobs.collect(), same.collect(), time.collect());
    println!("{:?}", Counter::<Real>::new("", &["d"], 0.0).err());
    let fresh = ["x".to_string(), "y".to_string()];
    println!("{:?} {:?} {:?}", jobs.relabel(&["p", "q"]), jobs.relabel(&fresh), fresh);
    drop(time);
    println!("{}", kept.collect());
}
