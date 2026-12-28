// A lookup that answers a view or stops with a message made for it, as h2's Store::index, a value lent
// out of an Option of a generic wrapper, as hyper-util's Pooled, and bytes a cell lends for one call,
// as the cached date of hyper.
use std::cell::RefCell;
use std::fmt::Debug;
use std::ops::{Deref, Index};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Id(u32);
struct Stream { id: Id, sent: Vec<u8> }
struct Store { slab: Vec<Stream> }
#[derive(Clone, Copy)]
struct Key { at: u32, id: Id }

impl Index<Key> for Store {
    type Output = Stream;
    fn index(&self, key: Key) -> &Stream {
        self.slab.get(key.at as usize).filter(|s| s.id == key.id).unwrap_or_else(|| {
            panic!("dangling key for {:?}", key.id);
        })
    }
}

trait Poolable: Send + Sized + 'static { fn is_open(&self) -> bool; }
trait Name: Clone + Debug + Send + 'static {}
impl Name for String {}
struct Conn { open: bool, sent: Vec<u32> }
impl Poolable for Conn { fn is_open(&self) -> bool { self.open } }

struct Pooled<T: Poolable, K: Name> { value: Option<T>, key: K }
impl<T: Poolable, K: Name> Pooled<T, K> {
    fn as_ref(&self) -> &T { self.value.as_ref().expect("not dropped") }
}
impl<T: Poolable, K: Name> Deref for Pooled<T, K> {
    type Target = T;
    fn deref(&self) -> &T { self.as_ref() }
}
fn told<T: Poolable, K: Name>(p: &Pooled<T, K>) -> String { format!("{:?} {}", p.key, p.is_open()) }

struct Date { bytes: [u8; 8], pos: usize }
impl Date { fn buffer(&self) -> &[u8] { &self.bytes[..self.pos] } }
thread_local!(static DATE: RefCell<Date> = RefCell::new(Date { bytes: *b"Tue, 01 ", pos: 7 }));
fn extend(out: &mut Vec<u8>) {
    DATE.with(|date| {
        out.extend_from_slice(date.borrow().buffer());
    })
}

fn main() {
    let store = Store { slab: vec![Stream { id: Id(3), sent: vec![1] }, Stream { id: Id(5), sent: vec![2, 3] }] };
    println!("{:?}", store[Key { at: 1, id: Id(5) }].sent);
    let p = Pooled { value: Some(Conn { open: true, sent: vec![4] }), key: "a".to_string() };
    println!("{} {:?}", told(&p), p.sent);
    let mut out = b"date: ".to_vec();
    extend(&mut out);
    DATE.with(|d| d.borrow_mut().pos = 3);
    extend(&mut out);
    println!("{}", String::from_utf8_lossy(&out));
    let asked = std::env::args().count() as u32;
    println!("{:?}", store[Key { at: asked - 1, id: Id(4) }].sent);
}
