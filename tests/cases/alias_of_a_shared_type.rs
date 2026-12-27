// An alias with a parameter that stands for a shared value: `type Shared<T> = Arc<Latch<T>>`.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

struct Latch<T> {
    taken: AtomicU32,
    value: T,
}

impl<T> Latch<T> {
    fn new(value: T) -> Self {
        Latch { taken: AtomicU32::new(0), value }
    }
    fn take(&self) -> u32 {
        self.taken.fetch_add(1, Ordering::SeqCst)
    }
}

type Shared<T> = Arc<Latch<T>>;
type Any<T> = Arc<T>;
type Listed<T> = Rc<RefCell<Vec<T>>>;
type Pair<T> = (Shared<T>, Rc<Latch<T>>);
type Texts<T> = Arc<Vec<T>>;

struct Holder {
    shared: Shared<u8>,
    any: Any<Latch<String>>,
    locked: Any<Mutex<u32>>,
    listed: Listed<u16>,
    pair: Pair<u32>,
    texts: Texts<String>,
}

fn again(l: &Shared<u8>) -> Shared<u8> {
    l.clone()
}

fn main() {
    let h = Holder {
        shared: Arc::new(Latch::new(5)),
        any: Arc::new(Latch::new("any".to_string())),
        locked: Arc::new(Mutex::new(1)),
        listed: Rc::new(RefCell::new(vec![1])),
        pair: (Arc::new(Latch::new(7)), Rc::new(Latch::new(8))),
        texts: Arc::new(vec!["a".to_string(), "b".to_string()]),
    };
    let (shared, any, locked, listed) = (again(&h.shared), h.any.clone(), h.locked.clone(), h.listed.clone());
    let (one, two) = h.pair.clone();
    shared.take();
    any.take();
    *locked.lock().unwrap() += 4;
    listed.borrow_mut().push(9);
    one.take();
    two.take();
    two.take();
    println!("{} {} {} {:?}", h.shared.take(), h.any.take(), h.locked.lock().unwrap(), h.listed.borrow());
    println!("{} {} {} {} {}", h.pair.0.take(), h.pair.1.take(), h.pair.0.value, h.any.value, h.shared.value);
    println!("{} {:?}", h.texts.len(), h.texts.clone());
}
