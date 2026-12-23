use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

struct Acc { total: u32, log: Vec<u32> }

fn add(a: &Rc<RefCell<Acc>>, v: u32) {
    let mut g = a.borrow_mut();
    g.total += v;
    g.log.push(v);
}

fn bump(m: Arc<Mutex<u32>>) {
    *m.lock().unwrap() += 1;
}

pub fn run() -> String {
    let a = Rc::new(RefCell::new(Acc { total: 0, log: Vec::new() }));
    let b = Rc::clone(&a);
    add(&a, 3);
    add(&b, 4);
    let n = Rc::strong_count(&a);
    let t = a.borrow().total;
    let len = b.borrow().log.len();
    drop(b);
    let m = Arc::new(Mutex::new(5u32));
    bump(m.clone());
    bump(Arc::clone(&m));
    let k = *m.lock().unwrap();
    format!("{n} {t} {len} {} {k} {}", Rc::strong_count(&a), Arc::strong_count(&m))
}
