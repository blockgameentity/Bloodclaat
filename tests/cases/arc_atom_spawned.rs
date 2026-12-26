// Threads given clones of `Arc`s of atomics, which hand them on by reference: to a function, and in a struct.
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

struct Handle { stop: Arc<AtomicBool>, join: Option<std::thread::JoinHandle<u64>> }
fn run(limit: u64, stop: &AtomicBool) -> u64 { let mut n = 0; while !stop.load(Ordering::Acquire) { n += 1; std::thread::yield_now(); } n.min(limit) }
fn spawn(limit: u64) -> Option<Handle> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let join = std::thread::Builder::new().name("runner".into()).spawn(move || run(limit, &flag)).ok()?;
    Some(Handle { stop, join: Some(join) })
}
impl Handle { fn stop(mut self) -> u64 { self.stop.store(true, Ordering::Release); self.join.take().unwrap().join().unwrap() } }

struct Line<'a> { pid: u32, seen: &'a AtomicBool, peak: &'a AtomicU64, tail: &'a Mutex<Vec<String>>, clean: &'a mut String }
impl Line<'_> {
    fn read(&mut self, line: &str) {
        self.clean.clear();
        self.clean.push_str(line.trim());
        self.peak.fetch_max(line.len() as u64 + self.pid as u64, Ordering::AcqRel);
        if self.clean == "stop" { self.seen.store(true, Ordering::Release); }
        self.tail.lock().unwrap().push(self.clean.clone());
    }
}
fn collect(peak: Arc<AtomicU64>, active: Arc<AtomicUsize>, tail: Arc<Mutex<Vec<String>>>) -> std::thread::JoinHandle<bool> {
    let seen = Arc::new(AtomicBool::new(false));
    let sinks: Vec<Vec<&'static str>> = vec![vec!["one ", "stop"], vec!["a longer line"]];
    active.store(sinks.len(), Ordering::Release);
    std::thread::spawn(move || {
        let readers: Vec<_> = sinks.into_iter().map(|sink| {
            let tail = Arc::clone(&tail);
            let peak = Arc::clone(&peak);
            let active = Arc::clone(&active);
            let seen = Arc::clone(&seen);
            std::thread::spawn(move || {
                let mut clean = String::new();
                let mut line = Line { pid: 100, seen: &seen, peak: &peak, tail: &tail, clean: &mut clean };
                for text in &sink { line.read(text); }
                active.fetch_sub(1, Ordering::AcqRel);
            })
        }).collect();
        for r in readers { r.join().unwrap(); }
        seen.load(Ordering::Acquire)
    })
}

struct Profiler { stop: Arc<AtomicBool>, raw: Arc<Mutex<u64>>, handle: Option<std::thread::JoinHandle<()>> }
fn sampler(hz: u32, stop: &AtomicBool, raw: &Mutex<u64>) { while !stop.load(Ordering::Acquire) { std::thread::yield_now(); } *raw.lock().unwrap() += hz as u64; }
impl Profiler {
    fn tick(&mut self) {
        let (hz, stop, raw) = (50, Arc::clone(&self.stop), Arc::clone(&self.raw));
        self.handle = std::thread::Builder::new().name("p".into()).spawn(move || sampler(hz, &stop, &raw)).ok();
    }
}

fn main() {
    println!("{}", spawn(0).unwrap().stop());
    let (peak, active, tail) = (Arc::new(AtomicU64::new(3)), Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(vec![])));
    let seen = collect(peak.clone(), active.clone(), tail.clone()).join().unwrap();
    let mut lines = tail.lock().unwrap().clone();
    lines.sort();
    println!("{seen} {} {} {lines:?}", peak.load(Ordering::Acquire), active.load(Ordering::Acquire));
    let mut p = Profiler { stop: Arc::new(AtomicBool::new(false)), raw: Arc::new(Mutex::new(1)), handle: None };
    p.tick();
    p.stop.store(true, Ordering::Release);
    p.handle.take().unwrap().join().unwrap();
    println!("{}", p.raw.lock().unwrap());
}
