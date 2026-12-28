//! Shared cells of many types, two of them named alike, each type in a slab of its own: written, read, grown, handed on,
//! ended by their last owner, used again and shared by threads.
use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock};

mod left {
    #[derive(Clone, Debug, Default)]
    pub struct Inner {
        pub name: String,
        pub parts: Vec<u32>,
    }
}

mod right {
    #[derive(Clone, Debug, Default)]
    pub struct Inner {
        pub at: u64,
    }
}

struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    below: RefCell<Vec<Rc<Node>>>,
}

struct Loud {
    name: String,
    log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Loud {
    fn drop(&mut self) {
        // A cell of another type is written while this one's slot is let go.
        self.log.borrow_mut().push(format!("end {}", self.name));
    }
}

fn named_alike(out: &mut String) {
    let left = Rc::new(RefCell::new(left::Inner::default()));
    let right = Rc::new(RefCell::new(right::Inner { at: 7 }));
    let again = left.clone();
    for n in 0..100 {
        again.borrow_mut().parts.push(n);
        right.borrow_mut().at += u64::from(n);
    }
    left.borrow_mut().name.push_str("left");
    out.push_str(&format!("{} {} {}\n", again.borrow().name, left.borrow().parts.len(), right.borrow().at));
    out.push_str(&format!("{} {}\n", right.borrow().at, Rc::strong_count(&left)));
}

fn tree(out: &mut String) {
    let root = Rc::new(Node { name: "root", parent: RefCell::new(Weak::new()), below: RefCell::new(Vec::new()) });
    for name in ["a", "b"] {
        let leaf = Rc::new(Node { name, parent: RefCell::new(Weak::new()), below: RefCell::new(Vec::new()) });
        *leaf.parent.borrow_mut() = Rc::downgrade(&root);
        root.below.borrow_mut().push(leaf);
    }
    let leaf = root.below.borrow_mut().pop().unwrap();
    let parent = leaf.parent.borrow().upgrade().unwrap();
    out.push_str(&format!("{} under {}\n", leaf.name, parent.name));
    drop(parent);
    drop(root);
    let up = leaf.parent.borrow().upgrade();
    let gone = up.is_none();
    let below = leaf.below.borrow().len();
    out.push_str(&format!("{} parent gone: {}, below: {}\n", leaf.name, gone, below));
}

fn ends(out: &mut String) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let first = Rc::new(RefCell::new(Loud { name: "first".into(), log: log.clone() }));
    let second = first.clone();
    drop(first);
    log.borrow_mut().push("one owner left".into());
    let old = second.replace(Loud { name: "next".into(), log: log.clone() });
    drop(second);
    drop(old);
    out.push_str(&format!("{}\n", log.borrow().join(", ")));
}

fn small_ones(out: &mut String) {
    let unit = Rc::new(RefCell::new(()));
    let once: OnceCell<String> = OnceCell::new();
    let table: Rc<RefCell<BTreeMap<String, Option<u8>>>> = Rc::default();
    let made = once.get_or_init(|| "made".to_string()).clone();
    table.borrow_mut().insert(made, Some(3));
    let taken = unit.try_borrow_mut().is_ok();
    let held = table.borrow_mut();
    let twice = table.try_borrow_mut().is_err();
    drop(held);
    out.push_str(&format!("{} {:?} {:?} {}\n", taken, once.set("late".into()), table.borrow(), twice));
}

fn threads(out: &mut String) {
    let sums = Arc::new(Mutex::new(vec![0u64; 3]));
    let names = Arc::new(RwLock::new(left::Inner::default()));
    let running: Vec<_> = (0..4)
        .map(|t| {
            let (sums, names) = (sums.clone(), names.clone());
            std::thread::spawn(move || {
                for n in 0..200usize {
                    sums.lock().unwrap()[n % 3] += 1;
                    if n % 50 == t {
                        names.write().unwrap().parts.push(1);
                    }
                }
                names.read().unwrap().parts.is_empty()
            })
        })
        .collect();
    for thread in running {
        thread.join().unwrap();
    }
    out.push_str(&format!("{:?} {}\n", sums.lock().unwrap(), names.read().unwrap().parts.len()));
}

pub fn run() -> String {
    let mut out = String::new();
    named_alike(&mut out);
    tree(&mut out);
    ends(&mut out);
    small_ones(&mut out);
    threads(&mut out);
    out
}
