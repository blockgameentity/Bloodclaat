//! `or_insert` of a value with a destructor: where the key is there, Rust drops what was given
//! at once.

use std::cell::RefCell;
use std::collections::HashMap;

thread_local! { static LOG: RefCell<String> = RefCell::new(String::new()); }

fn log(line: String) {
    LOG.with(|l| l.borrow_mut().push_str(&format!("{line}\n")));
}

struct Noisy(String);

impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("drop {}", self.0));
    }
}

fn hashed() {
    let mut held: HashMap<u64, Noisy> = HashMap::new();
    held.entry(1).or_insert(Noisy("first".to_string()));
    log("one".to_string());
    held.entry(1).or_insert(Noisy("again".to_string()));
    log("two".to_string());
    let given = Noisy("named".to_string());
    held.entry(2).or_insert(given);
    let spare = Noisy("spare".to_string());
    held.entry(2).or_insert(spare);
    // A `HashMap` ends what it holds in no fixed order, so each is taken out first.
    held.remove(&1);
    log("three".to_string());
    held.remove(&2);
}

pub fn run() -> String {
    hashed();
    LOG.with(|l| l.borrow().clone())
}
