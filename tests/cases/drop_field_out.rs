// A field moved out of a value that nothing else of has drop work: it ends where it is taken to,
// and nothing of what is left ends again, on every way out.
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Noisy(String, Log);
impl Drop for Noisy {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("drop {}", self.0));
    }
}

struct Holder {
    n: u32,
    inner: Noisy,
}
struct Outer {
    held: Holder,
    tag: u32,
}

fn make(name: &str, log: &Log) -> Holder {
    Holder { n: 1, inner: Noisy(name.to_string(), log.clone()) }
}

fn take(h: Holder) -> Noisy {
    h.inner
}

fn deep(o: Outer) -> Noisy {
    o.held.inner
}

fn maybe(name: &str, log: &Log, pick: bool) -> u32 {
    let h = make(name, log);
    let n = h.n;
    if pick {
        let got = h.inner;
        log.borrow_mut().push(format!("took {}", got.0));
        return n + 1;
    }
    log.borrow_mut().push("kept".to_string());
    n
}

fn around(log: &Log) -> Option<u32> {
    for i in 0..3 {
        let h = make(&format!("loop{i}"), log);
        if i == 1 {
            let got = h.inner;
            log.borrow_mut().push(format!("loop took {}", got.0));
            continue;
        }
        if i == 2 {
            break;
        }
    }
    let h = make("last", log);
    let got = h.inner;
    let n = "x".parse::<u32>().ok()?;
    drop(got);
    Some(n)
}

fn main() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    {
        let a = take(make("a", &log));
        let b = deep(Outer { held: make("b", &log), tag: 2 });
        log.borrow_mut().push(format!("have {} {}", a.0, b.0));
    }
    let yes = maybe("yes", &log, true);
    log.borrow_mut().push(format!("{yes}"));
    let no = maybe("no", &log, false);
    log.borrow_mut().push(format!("{no}"));
    let out = around(&log);
    log.borrow_mut().push(format!("{out:?}"));
    for line in log.borrow().iter() {
        println!("{line}");
    }
}
