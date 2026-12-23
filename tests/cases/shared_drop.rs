//! The value behind the last handle is dropped, at Rust's place, and guards end on every way out.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

static mut TRACE: u64 = 0;

fn mark(v: u64) {
    unsafe { TRACE = TRACE * 100 + v }
}

struct Noisy(u64);

impl Drop for Noisy {
    fn drop(&mut self) {
        mark(self.0);
    }
}

fn keep(a: Rc<RefCell<Noisy>>) {
    mark(1);
    let _ = a.borrow().0;
}

fn scoped() {
    let a = Rc::new(RefCell::new(Noisy(9)));
    let b = a.clone();
    {
        let _c = Rc::clone(&b);
        mark(Rc::strong_count(&a) as u64);
    }
    keep(b);
    mark(Rc::strong_count(&a) as u64);
    let moved = a;
    mark(2);
    drop(moved);
    mark(3);
}

fn early(a: &Rc<RefCell<Vec<u32>>>, stop: u32) -> Option<u32> {
    let mut g = a.borrow_mut();
    for i in 0..10 {
        if i == stop {
            return None;
        }
        if i > 6 {
            break;
        }
        g.push(i);
    }
    let last = g.last().copied()?;
    Some(last + g.len() as u32)
}

fn next() -> u32 {
    mark(5);
    40
}

pub fn run() -> String {
    scoped();
    let list = Rc::new(RefCell::new(vec![100u32]));
    let first = early(&list, 2);
    let second = early(&list, 20);
    let third = early(&list, 0);
    list.borrow_mut().push(next());
    list.borrow_mut()[0] += next();
    let total: u32 = list.borrow().iter().sum();
    let a = list.borrow();
    let b = list.borrow();
    let both = a.len() + b.len();
    drop(a);
    drop(b);
    *list.borrow_mut() = vec![7, 8];
    let shared = Arc::new(Mutex::new(String::from("a")));
    let other = Arc::clone(&shared);
    for _ in 0..3 {
        other.lock().unwrap().push('b');
    }
    let text = shared.lock().unwrap().clone();
    let n = if list.borrow()[0] == 7 { list.borrow_mut().pop().unwrap() as usize } else { 0 };
    let trace = unsafe { TRACE };
    format!("{first:?} {second:?} {third:?} {total} {both} {text} {n} {} {trace}", list.borrow().len())
}
