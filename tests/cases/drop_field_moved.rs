//! A field moved out of a local struct: the others end where the local would have.
use std::cell::RefCell;

thread_local!(static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn log(s: String) {
    LOG.with(|l| l.borrow_mut().push(s));
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("end {}", self.0));
    }
}

struct Job {
    wait: Box<dyn FnOnce() -> bool + Send>,
    finish: Box<dyn FnOnce(bool) + Send>,
}

fn job(a: &'static str, b: &'static str) -> Job {
    let first = Noisy(a);
    let second = Noisy(b);
    Job {
        wait: Box::new(move || { let own = first; log(format!("wait {}", own.0)); true }),
        finish: Box::new(move |ok| { let own = second; log(format!("finish {} {ok}", own.0)); }),
    }
}

fn both() {
    let job = job("w", "f");
    let ok = (job.wait)();
    log("between".to_string());
    (job.finish)(ok);
    log("both done".to_string());
}

struct Three {
    one: Noisy,
    two: Noisy,
    three: Noisy,
    count: u32,
}

fn take(n: Noisy) {
    log(format!("took {}", n.0));
}

fn one_of_three(stop: bool) -> u32 {
    let held = Three { one: Noisy("one"), two: Noisy("two"), three: Noisy("three"), count: 3 };
    take(held.two);
    if stop {
        return 0;
    }
    log(format!("kept {} {}", held.one.0, held.three.0));
    held.count
}

pub fn run() -> String {
    both();
    log(format!("{}", one_of_three(true)));
    log(format!("{}", one_of_three(false)));
    LOG.with(|l| l.borrow().join("\n"))
}
