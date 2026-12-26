// The address of a struct that holds a lock, only logged and compared.
use std::sync::Mutex;
struct Waiter { crit: Mutex<u64>, name: &'static str }
fn wait_end(begin: u64, object: u64, stamp: u64) -> (u64, bool, u64) { (begin, object != 0, stamp) }
fn end(begin: u64, w: &Waiter) -> (u64, bool, u64) { let stamp = *w.crit.lock().unwrap(); wait_end(begin, w as *const Waiter as u64, stamp) }
fn same(a: &Waiter, b: &Waiter) -> bool { a as *const Waiter as usize == b as *const Waiter as usize }
fn main() { let a = Waiter { crit: Mutex::new(5), name: "a" }; let b = Waiter { crit: Mutex::new(5), name: "a" }; println!("{:?} {} {} {}", end(1, &a), same(&a, &a), same(&a, &b), a.name.len() + b.name.len()); }
