// A derived `Clone` of a struct that shares a lock, or a `RefCell`, with something that keeps a `Cell` in it: the
// clone is one more holder of the same value, not a copy of it.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, RwLock};

struct Inner {
    queue: String,
    sent: Cell<u32>,
}

#[derive(Clone)]
struct Link {
    url: Arc<str>,
    inner: Arc<RwLock<Option<Inner>>>,
}

#[derive(Clone)]
struct Desk {
    name: String,
    open: Rc<RefCell<Inner>>,
    own: Cell<u8>,
}

impl Link {
    fn send(&self) -> u32 {
        match self.inner.write().unwrap().as_mut() {
            Some(inner) => {
                inner.sent.set(inner.sent.get() + 1);
                inner.sent.get()
            }
            None => 0,
        }
    }
}

pub fn run() -> String {
    let link = Link { url: Arc::from("amqp"), inner: Arc::new(RwLock::new(None)) };
    let other = link.clone();
    let mut out = format!("{} {}", other.url, other.send());
    *link.inner.write().unwrap() = Some(Inner { queue: "reply".to_string(), sent: Cell::new(4) });
    out += &format!(" {} {}", other.send(), link.send());
    drop(link);
    out += &format!(" {} {}", other.send(), Arc::strong_count(&other.inner));
    let desk = Desk { name: "a".to_string(), open: Rc::new(RefCell::new(Inner { queue: "q".to_string(), sent: Cell::new(1) })), own: Cell::new(1) };
    let second = desk.clone();
    second.own.set(9);
    second.open.borrow_mut().queue.push('!');
    let sent = desk.open.borrow_mut().sent.get();
    let queue = desk.open.borrow_mut().queue.clone();
    out + &format!(" {} {} {sent} {queue} {}", desk.name, desk.own.get(), Rc::strong_count(&desk.open))
}
