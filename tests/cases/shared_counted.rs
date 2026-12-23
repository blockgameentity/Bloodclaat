//! An `Arc` or `Rc` of a value with a `Drop`, or seen as `dyn` with one, is a counted slot: every
//! holder reads the one value and it ends with the last of them.
use std::rc::Rc;
use std::sync::{Arc, Mutex, Weak};

struct Noisy {
    log: Arc<Mutex<Vec<u32>>>,
    id: u32,
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        self.log.lock().unwrap().push(self.id);
    }
}

trait Named: Send + Sync {
    fn name(&self) -> String;
}

impl Named for Noisy {
    fn name(&self) -> String {
        format!("{}{}", self.name, self.id)
    }
}

struct Holder {
    data: Arc<dyn Named>,
    weak: Weak<Noisy>,
}

struct Pair {
    first: Arc<Noisy>,
    second: Arc<Noisy>,
}

impl Drop for Pair {
    fn drop(&mut self) {}
}

fn make(log: &Arc<Mutex<Vec<u32>>>, id: u32) -> Arc<Noisy> {
    Arc::new(Noisy { log: Arc::clone(log), id, name: "n".to_string() })
}

fn read(n: &Noisy) -> u32 {
    n.id
}

/// Compared by its id, whatever it shares.
struct Tag {
    id: u32,
    seen: Option<Arc<Noisy>>,
}

impl PartialEq for Tag {
    fn eq(&self, other: &Tag) -> bool {
        self.id == other.id
    }
}

#[derive(PartialEq)]
struct Tagged {
    tag: Tag,
}

pub fn run() -> String {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut out = String::new();
    {
        let a = make(&log, 1);
        let b = a.clone();
        let x = Tagged { tag: Tag { id: 5, seen: Some(a.clone()) } };
        let y = Tagged { tag: Tag { id: 5, seen: None } };
        let same = x == y && x.tag == y.tag && x.tag.seen.is_some();
        out.push_str(&format!("{same};"));
        drop(x);
        out.push_str(&format!("{} {} {} {};", a.id, b.name, read(&b), Arc::strong_count(&a)));
        let weak = Arc::downgrade(&a);
        let holder = Holder { data: Arc::new(Noisy { log: log.clone(), id: 2, name: "d".to_string() }), weak };
        let other = Arc::clone(&holder.data);
        out.push_str(&format!("{} {} {};", holder.data.name(), other.name(), Arc::ptr_eq(&holder.data, &other)));
        drop(a);
        let alive = holder.weak.upgrade().is_some();
        let seen = log.lock().unwrap().clone();
        out.push_str(&format!("{:?} {alive};", seen));
        drop(b);
        let gone = holder.weak.upgrade().is_none();
        let seen = log.lock().unwrap().clone();
        out.push_str(&format!("{:?} {gone};", seen));
    }
    let end = log.lock().unwrap().clone();
    {
        let r = Rc::new(Pair { first: make(&log, 3), second: make(&log, 4) });
        let s = r.clone();
        let sum = s.first.id + s.second.id;
        let name = s.first.name.clone();
        out.push_str(&format!("{sum} {name} {} {};", Rc::strong_count(&r), Arc::strong_count(&s.second)));
    }
    let last = log.lock().unwrap().clone();
    format!("{out} {end:?} {last:?}")
}
