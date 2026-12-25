//! `..base` of a struct whose values end something: the fields not given are moved out of the base.
use std::cell::RefCell;

thread_local!(static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn log(s: String) {
    LOG.with(|l| l.borrow_mut().push(s));
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("end {}", self.0));
    }
}

struct Queue {
    bound_first: bool,
    deferred: u32,
    jobs: Vec<Noisy>,
}

fn base(n: u32) -> Queue {
    log(format!("made {n}"));
    Queue { bound_first: false, deferred: n, jobs: vec![Noisy(n)] }
}

fn flag() -> bool {
    log("flag".to_string());
    true
}

fn from_call(n: u32) -> Queue {
    Queue { bound_first: flag(), ..base(n) }
}

fn from_local() {
    let old = base(2);
    let new = Queue { deferred: 7, ..old };
    log(format!("{} {} {}", new.bound_first, new.deferred, new.jobs.len()));
}

fn early(stop: bool) -> Option<u32> {
    let q = Queue { bound_first: true, ..base(3) };
    if stop {
        return None;
    }
    Some(q.deferred)
}

pub fn run() -> String {
    {
        let q = from_call(1);
        log(format!("{} {}", q.bound_first, q.jobs.len()));
    }
    log("out".to_string());
    from_local();
    log(format!("{:?}", early(true)));
    log(format!("{:?}", early(false)));
    LOG.with(|l| l.borrow().join("\n"))
}
