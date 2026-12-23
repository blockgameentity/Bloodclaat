use std::cell::RefCell;
use std::sync::Mutex;

static SEEN: Mutex<Option<Vec<u64>>> = Mutex::new(None);

thread_local! { static MEMO: RefCell<Option<Vec<u64>>> = RefCell::new(None); }

struct S { list: Option<Vec<u64>>, on: bool }

fn direct(s: &mut S) {
    if let Some(l) = s.list.as_mut() && !l.is_empty() {
        l.push(8);
    }
}

fn after(s: &mut S, x: u64) {
    if x > 0 && let Some(l) = s.list.as_mut() {
        l.push(x);
    }
}

fn shrink() {
    if let Some(l) = SEEN.lock().unwrap().as_mut() && l.len() > 1 {
        l.truncate(1);
    }
}

fn forget(x: u64) {
    if x > 0 && let Some(l) = SEEN.lock().unwrap().as_mut() {
        l.push(x);
    }
}

fn memo(x: u64) {
    MEMO.with(|t| {
        if let Some(t) = t.borrow_mut().as_mut() && t[0] == 1 {
            t[0] = x;
        }
    });
}

pub fn run() -> String {
    let mut s = S { list: Some(vec![1]), on: true };
    direct(&mut s);
    after(&mut s, 3);
    *SEEN.lock().unwrap() = Some(vec![1, 2]);
    shrink();
    forget(4);
    MEMO.with(|t| *t.borrow_mut() = Some(vec![1]));
    memo(6);
    let m = MEMO.with(|t| t.borrow().clone());
    format!("{:?} {} {:?} {:?}", s.list, s.on, SEEN.lock().unwrap().as_ref(), m)
}
