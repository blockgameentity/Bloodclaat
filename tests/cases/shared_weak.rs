//! `Weak`: upgrading while an owner is left, counts of both kinds, `try_unwrap` and `into_inner`.
use std::cell::RefCell;
use std::rc::{Rc, Weak};


struct Noisy(String, Log);

impl Drop for Noisy {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("drop {}", self.0));
    }
}

type Log = Rc<RefCell<Vec<String>>>;

fn log(out: &Log, s: String) {
    out.borrow_mut().push(s);
}

struct Watch { seen: Weak<RefCell<Noisy>> }

fn watching(out: &Log) {
    let strong = Rc::new(RefCell::new(Noisy("a".to_string(), out.clone())));
    let watch = Watch { seen: Rc::downgrade(&strong) };
    let other = watch.seen.clone();
    log(out, format!("{} {}", Rc::strong_count(&strong), Rc::weak_count(&strong)));
    match watch.seen.upgrade() {
        Some(up) => log(out, format!("up {} {}", up.borrow().0, Rc::strong_count(&strong))),
        None => log(out, "gone".to_string()),
    }
    drop(strong);
    log(out, format!("{}", watch.seen.upgrade().is_none()));
    log(out, format!("{} {}", other.strong_count(), other.upgrade().is_some()));
    let empty: Weak<RefCell<Noisy>> = Weak::new();
    log(out, format!("{}", empty.upgrade().is_none()));
}

fn taking(out: &Log) {
    let one = Rc::new(RefCell::new(Noisy("b".to_string(), out.clone())));
    let two = Rc::clone(&one);
    log(out, format!("{}", Rc::ptr_eq(&one, &two)));
    let back = match Rc::try_unwrap(one) {
        Ok(_cell) => return,
        Err(rc) => rc,
    };
    drop(two);
    match Rc::try_unwrap(back) {
        Ok(cell) => {
            let v = cell.into_inner();
            log(out, format!("own {}", v.0));
        }
        Err(rc) => log(out, format!("shared {}", Rc::strong_count(&rc))),
    }
    let last = Rc::new(RefCell::new(Noisy("c".to_string(), out.clone())));
    if let Some(cell) = Rc::into_inner(last) {
        let v = cell.into_inner();
        log(out, format!("inner {}", v.0));
    }
    log(out, "end".to_string());
}

pub fn run() -> String {
    let out: Log = Rc::new(RefCell::new(Vec::new()));
    watching(&out);
    taking(&out);
    let text = out.borrow().join("; ");
    text
}
