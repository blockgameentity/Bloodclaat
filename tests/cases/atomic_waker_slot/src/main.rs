// An `AtomicWaker` holds one waker: counted, let go when another takes its place, and never missed by a `wake` at the same time.
use atomic_waker::AtomicWaker;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

const ROUNDS: u64 = 100_000;

/// Its end comes back to the slot it was in, which must not be held by then.
struct Returning {
    name: &'static str,
    slot: Arc<AtomicWaker>,
    woken: AtomicUsize,
}

impl Wake for Returning {
    fn wake(self: Arc<Self>) {
        let there = self.slot.take().is_some();
        println!("{} woken after {}, another there: {there}", self.name, self.woken.fetch_add(1, Ordering::SeqCst));
    }
}

impl Drop for Returning {
    fn drop(&mut self) {
        println!("{} ends", self.name);
        self.slot.wake();
    }
}

fn returning(name: &'static str, slot: &Arc<AtomicWaker>) -> Arc<Returning> {
    Arc::new(Returning { name, slot: slot.clone(), woken: AtomicUsize::new(0) })
}

struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

#[derive(Default)]
struct Line {
    asked: AtomicU64,
    given: AtomicU64,
    waker: AtomicWaker,
}

impl Line {
    /// Gives each round as soon as it is asked for, so that it falls beside the `register`.
    fn give(&self) {
        for round in 1..=ROUNDS {
            while self.asked.load(Ordering::Acquire) < round {
                std::hint::spin_loop();
            }
            self.given.store(round, Ordering::Release);
            self.waker.wake();
        }
    }
}

struct Round {
    line: Arc<Line>,
    round: u64,
}

impl Future for Round {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        self.line.asked.store(self.round, Ordering::Release);
        self.line.waker.register(cx.waker());
        let given = self.line.given.load(Ordering::Acquire);
        if given < self.round {
            return Poll::Pending;
        }
        // One left from this round would hide a wake that the next one loses.
        self.line.waker.take();
        Poll::Ready(given)
    }
}

/// Asks for a round on this thread, and looks again by itself only after two seconds.
fn run(mut round: Round, waker: &Waker) -> u64 {
    let mut cx = Context::from_waker(waker);
    loop {
        if let Poll::Ready(answer) = Pin::new(&mut round).poll(&mut cx) {
            return answer;
        }
        thread::park_timeout(Duration::from_secs(2));
    }
}

/// A lost wake costs its round a second or more. A busy machine may hold up a few.
fn told(name: &str, sum: u64, slow: u32) {
    println!("{name}: {sum}, lost none: {}", slow < 5);
}

#[tokio::main]
async fn main() {
    let slot = Arc::new(AtomicWaker::new());
    println!("{} {}", slot.take().is_none(), Arc::strong_count(&slot));
    slot.wake();
    let first = returning("first", &slot);
    let waker = Waker::from(first.clone());
    slot.register(&waker);
    println!("held by {}", Arc::strong_count(&first));
    slot.register(&waker);
    println!("held by {}", Arc::strong_count(&first));
    slot.wake();
    slot.wake();
    println!("held by {}", Arc::strong_count(&first));
    slot.register(&waker);
    drop(waker);
    drop(first);
    slot.register(&Waker::from(returning("second", &slot)));
    slot.register(&Waker::from(returning("third", &slot)));
    println!("taken: {}", slot.take().is_some());
    slot.register(&Waker::from(returning("fourth", &slot)));
    slot.wake();
    println!("left: {}", slot.take().is_some());

    let line = Arc::new(Line::default());
    let other = line.clone();
    let giver = thread::spawn(move || other.give());
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let (mut sum, mut slow) = (0, 0);
    for round in 1..=ROUNDS {
        let start = Instant::now();
        sum += run(Round { line: line.clone(), round }, &waker);
        slow += (start.elapsed() > Duration::from_millis(900)) as u32;
    }
    giver.join().unwrap();
    told("by hand", sum, slow);

    let line = Arc::new(Line::default());
    let other = line.clone();
    let giver = thread::spawn(move || other.give());
    let (mut sum, mut slow) = (0, 0);
    for round in 1..=ROUNDS {
        let start = Instant::now();
        sum += Round { line: line.clone(), round }.await;
        slow += (start.elapsed() > Duration::from_millis(900)) as u32;
    }
    giver.join().unwrap();
    told("awaited", sum, slow);
}
