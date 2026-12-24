// What the closure given to a thread-local's `with` moves on is dropped where it goes, once. One
// that only reads or may skip a capture with drop work is a gap, which no case can hold.

use std::cell::RefCell;

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn note(text: String) {
    LOG.with(|log| log.borrow_mut().push(text));
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        note(format!("end {}", self.0));
    }
}

fn keep(noisy: Noisy) -> u32 {
    noisy.0
}

fn given_away() {
    let held = Noisy(1);
    LOG.with(|_| {
        note("inside".to_string());
        drop(held);
    });
    note("after".to_string());
}

fn passed() {
    let held = Noisy(2);
    let n = LOG.with(move |_| keep(held));
    note(format!("after {n}"));
}

fn named() {
    let held = Noisy(3);
    LOG.with(|_| {
        let _taken = held;
        note("inside".to_string());
    });
    note("after".to_string());
}

pub fn run() -> String {
    given_away();
    passed();
    named();
    LOG.with(|log| log.borrow().join(", "))
}
