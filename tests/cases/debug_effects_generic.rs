//! `Debug` of generic structs whose derived one has effects, as they read a shared count.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
struct Ping {
    serial: Arc<AtomicU32>,
}

#[derive(Debug)]
struct Sender<T> {
    queue: Vec<T>,
    ping: Ping,
}

fn main() {
    let ping = Ping { serial: Arc::new(AtomicU32::new(2)) };
    let s = Sender { queue: vec![1u64], ping: ping.clone() };
    ping.serial.fetch_add(5, Ordering::SeqCst);
    println!("{s:?}");
    let text = Sender { queue: vec![String::from("a")], ping };
    println!("{:?} {}", text, text.queue.len());
    hand();
    given(ping_of(9));
}

struct Tagged<T> {
    word: Arc<AtomicU32>,
    kept: std::marker::PhantomData<T>,
}

impl<T> std::fmt::Debug for Tagged<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let data = self.word.load(Ordering::SeqCst);
        f.debug_struct("Tagged").field("raw", &(data >> 1)).field("tag", &(data & 1)).finish()
    }
}

impl<T> std::fmt::Display for Tagged<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.word.load(Ordering::SeqCst))
    }
}

fn hand() {
    let t: Tagged<u8> = Tagged { word: Arc::new(AtomicU32::new(7)), kept: std::marker::PhantomData };
    println!("{t:?} {t}");
}

fn ping_of(n: u32) -> Ping {
    Ping { serial: Arc::new(AtomicU32::new(n)) }
}

/// Given a type whose formatting has effects, as the errors of the AWS SDK are.
#[derive(Debug)]
enum Failed<E, R> {
    Never,
    Late(u8),
    Answered(Answered<E, R>),
    Broken { why: Option<E>, raw: R },
}

#[derive(Debug)]
struct Answered<E, R> {
    source: E,
    raw: R,
}

fn shown<E: std::fmt::Debug>(what: &str, error: E) -> String {
    format!("{what}: {error:?} {error:#?}")
}

fn given(ping: Ping) {
    let never: Failed<String, Ping> = Failed::Never;
    let late: Failed<String, Ping> = Failed::Late(3);
    println!("{}\n{}", shown("put", never), shown("get", late));
    println!("{}", shown("head", Failed::Answered(Answered { source: "NotFound", raw: ping.clone() })));
    println!("{}", shown("tag", Failed::Broken { why: Some(ping.clone()), raw: vec![ping] }));
}
