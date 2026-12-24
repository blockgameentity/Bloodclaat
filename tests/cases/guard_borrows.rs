// A `&mut` into a temporary guard: the guard lives as long as the borrow, so writes reach the cell.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

struct S {
    n: u32,
    v: Vec<u32>,
    inner: (u32, u32),
}

fn new() -> S {
    S { n: 1, v: vec![1], inner: (0, 0) }
}

fn bump(s: &mut S) {
    s.n += 100;
}

fn add(by: u32, n: &mut u32) {
    *n += by;
}

fn swap(a: &mut u32, b: &mut u32) {
    std::mem::swap(a, b);
}

struct Holder {
    lock: Mutex<S>,
}

pub fn run() -> String {
    let mut out = String::new();
    let v = Rc::new(RefCell::new(new()));
    let w = v.clone();
    {
        let t = &mut *v.borrow_mut();
        t.n = 7;
    }
    out += &format!("{};", w.borrow().n);
    {
        let n = &mut v.borrow_mut().n;
        *n += 1;
    }
    out += &format!("{};", w.borrow().n);
    {
        let a = &mut v.borrow_mut().inner;
        a.1 += 3;
    }
    out += &format!("{};", w.borrow().inner.1);
    {
        let l = &mut v.borrow_mut().v;
        l.push(5);
        l.push(6);
    }
    out += &format!("{};", w.borrow().v.len());
    {
        let first = &mut v.borrow_mut().v[0];
        *first += 10;
    }
    out += &format!("{};", w.borrow().v[0]);
    bump(&mut v.borrow_mut());
    out += &format!("{};", w.borrow().n);
    bump(&mut *v.borrow_mut());
    out += &format!("{};", w.borrow().n);
    add(2, &mut v.borrow_mut().n);
    out += &format!("{};", w.borrow().n);
    let other = Rc::new(RefCell::new(5u32));
    swap(&mut v.borrow_mut().n, &mut other.borrow_mut());
    out += &format!("{} {};", w.borrow().n, *other.borrow());
    let m = Arc::new(Mutex::new(new()));
    {
        let t = &mut *m.lock().unwrap();
        t.n = 9;
        t.inner.1 = 4;
    }
    out += &format!("{};", m.lock().unwrap().n);
    out += &format!("{};", m.lock().unwrap().inner.1);
    let r = RwLock::new(3u32);
    {
        let x = &mut *r.write().unwrap();
        *x += 1;
    }
    out += &format!("{};", *r.read().unwrap());
    let h = Holder { lock: Mutex::new(new()) };
    {
        let s: &mut S = &mut h.lock.lock().unwrap();
        s.n = 11;
    }
    out += &format!("{};", h.lock.lock().unwrap().n);
    let b = Rc::new(RefCell::new(Box::new(new())));
    {
        let s = &mut **b.borrow_mut();
        s.n = 13;
    }
    out += &format!("{};", b.borrow().n);
    {
        let S { ref mut n, .. } = *v.borrow_mut();
        *n += 1000;
    }
    out += &format!("{};", w.borrow().n);
    {
        let shared = &v.borrow().n;
        out += &format!("{shared};");
    }
    out
}
