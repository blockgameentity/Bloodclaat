//! Hand-written `clone`s that build the value from clones and copies of its own fields, which is what
//! Blood's `clone` does.
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Arc};

struct Sender<T> {
    sender: mpsc::Sender<T>,
    ping: Arc<AtomicU32>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Sender<T> {
        Sender { sender: self.sender.clone(), ping: self.ping.clone() }
    }
}

struct Handle {
    inner: Arc<u32>,
    mark: PhantomData<u8>,
}

impl Clone for Handle {
    fn clone(&self) -> Self {
        Handle { inner: self.inner.clone(), mark: PhantomData }
    }
}

struct Map<V> {
    values: Vec<V>,
    head: u32,
    free: u32,
}

impl<V: Clone> Clone for Map<V> {
    fn clone(&self) -> Self {
        Self { values: self.values.clone(), ..*self }
    }
}

enum Unexpected {
    None,
    Some(u32, u8),
    Chain(Arc<u32>),
}

impl Clone for Unexpected {
    fn clone(&self) -> Self {
        match self {
            Unexpected::None => Unexpected::None,
            Unexpected::Some(span, delimiter) => Unexpected::Some(*span, *delimiter),
            Unexpected::Chain(next) => Unexpected::Chain(next.clone()),
        }
    }
}

fn shown(u: &Unexpected) -> String {
    match u {
        Unexpected::None => "none".to_string(),
        Unexpected::Some(a, b) => format!("{a} {b}"),
        Unexpected::Chain(c) => format!("chain {c}"),
    }
}

pub fn run() -> String {
    let (tx, rx) = mpsc::channel::<u32>();
    let a = Sender { sender: tx, ping: Arc::new(AtomicU32::new(0)) };
    let b = a.clone();
    b.ping.fetch_add(2, Ordering::Relaxed);
    b.sender.send(7).unwrap();
    a.sender.send(8).unwrap();
    let h = Handle { inner: Arc::new(5), mark: PhantomData };
    let k = h.clone();
    let m = Map { values: vec![1u32, 2], head: 3, free: 4 };
    let mut n = m.clone();
    n.values.push(9);
    n.head = 30;
    let u = [Unexpected::None, Unexpected::Some(1, 2), Unexpected::Chain(Arc::new(3))];
    let v: Vec<String> = u.iter().map(|x| shown(&x.clone())).collect();
    format!(
        "{} {} {} {} {:?} {} {} {:?} {} {}",
        a.ping.load(Ordering::Relaxed),
        rx.recv().unwrap(),
        rx.recv().unwrap(),
        k.inner,
        m.values,
        m.head,
        n.free,
        n.values,
        n.head,
        v.join(",")
    )
}
