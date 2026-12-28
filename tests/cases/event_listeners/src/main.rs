//! The events of event-listener: who is notified and in what order, what a listener that ends hands on, and that no wake
//! is lost where threads and tasks listen, take, give up and notify at once. A lost one ends in "lost", not in a hang.
use event_listener::{Event, EventListener, Listener};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

static GLOBAL: Event = Event::new();

fn asked(listener: &mut EventListener, cx: &mut Context<'_>) -> Poll<()> {
    Pin::new(listener).poll(cx)
}

fn ready(listener: &mut EventListener) -> bool {
    let mut cx = Context::from_waker(Waker::noop());
    asked(listener, &mut cx).is_ready()
}

fn order() {
    let event = Event::new();
    println!("none: {} {} {}", event.notify(1), event.total_listeners(), event.is_notified());
    let mut all: Vec<EventListener> = (0..5).map(|_| event.listen()).collect();
    println!("{} listen", event.total_listeners());
    // `notify` counts those that are notified already, `notify_additional` does not.
    println!("{} {} {}", event.notify(2), event.notify(2), event.notify(1));
    println!("{} {}", event.notify_additional(1), event.is_notified());
    println!("{:?}", all.iter_mut().map(ready).collect::<Vec<_>>().len());
    println!("left {}", event.total_listeners());
    println!("{} {}", event.notify_relaxed(9), event.notify_additional_relaxed(9));

    let other = Event::new();
    let (a, b) = (other.listen(), other.listen());
    println!("{} {} {}", a.same_event(&b), a.listens_to(&other), a.listens_to(&event));
}

fn handed_on() {
    let event = Event::new();
    let (first, mut second, mut third) = (event.listen(), event.listen(), event.listen());
    event.notify(1);
    drop(first);
    println!("second {} third {}", ready(&mut second), ready(&mut third));
    // One that is thrown away keeps its notification.
    let (first, mut second) = (event.listen(), event.listen());
    println!("{}", event.notify(usize::MAX));
    drop(third);
    println!("discarded {} {}", first.discard(), ready(&mut second));
    let (first, mut second) = (event.listen(), event.listen());
    event.notify(1);
    println!("discarded {} {}", first.discard(), ready(&mut second));
    // One that nobody notified hands nothing on.
    drop(event.listen());
    println!("{} {}", ready(&mut second), event.total_listeners());
}

fn waiting() {
    let event = Event::new();
    println!("{:?}", event.listen().wait_timeout(Duration::from_millis(5)));
    println!("{:?} {}", event.listen().wait_deadline(Instant::now()), event.total_listeners());
    let listener = event.listen();
    event.notify(1);
    println!("{:?}", listener.wait_timeout(Duration::from_secs(20)));
    let listener = GLOBAL.listen();
    let other = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(10));
        GLOBAL.notify(1)
    });
    listener.wait();
    println!("global {}", other.join().unwrap());
}

/// Tokens under an event, taken as every user of the crate does: try, listen, try again, wait.
struct Tokens {
    free: AtomicUsize,
    event: Event,
}

impl Tokens {
    fn try_take(&self) -> bool {
        self.free.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_ok()
    }

    fn give(&self) {
        self.free.fetch_add(1, Ordering::SeqCst);
        self.event.notify(1);
    }

    fn take(&self) {
        loop {
            if self.try_take() {
                return;
            }
            let listener = self.event.listen();
            if self.try_take() {
                return; // The listener ends here, perhaps notified: another one has to hear of it.
            }
            if listener.wait_timeout(Duration::from_secs(20)).is_none() {
                println!("lost");
                std::process::exit(1);
            }
        }
    }

    /// A lost wake is told by `watched`.
    async fn take_async(&self) {
        loop {
            if self.try_take() {
                return;
            }
            let listener = self.event.listen();
            if self.try_take() {
                return;
            }
            listener.await;
        }
    }
}

/// Ends the program where what follows takes far too long, which is where a task waits for a wake that was lost.
fn watched() -> Arc<AtomicBool> {
    let over = Arc::new(AtomicBool::new(false));
    let seen = over.clone();
    std::thread::spawn(move || {
        for _ in 0..600 {
            std::thread::sleep(Duration::from_millis(100));
            if seen.load(Ordering::SeqCst) {
                return;
            }
        }
        println!("lost");
        std::process::exit(1);
    });
    over
}

fn threads() {
    let tokens = Arc::new(Tokens { free: AtomicUsize::new(2), event: Event::new() });
    let inside = Arc::new(AtomicUsize::new(0));
    let hands: Vec<_> = (0..8)
        .map(|_| {
            let (tokens, inside) = (tokens.clone(), inside.clone());
            std::thread::spawn(move || {
                let mut most = 0;
                for _ in 0..200 {
                    tokens.take();
                    most = most.max(inside.fetch_add(1, Ordering::SeqCst) + 1);
                    std::thread::yield_now();
                    inside.fetch_sub(1, Ordering::SeqCst);
                    tokens.give();
                }
                most
            })
        })
        .collect();
    let most = hands.into_iter().map(|h| h.join().unwrap()).max().unwrap();
    println!("threads: at most two inside {}, {} free, {} listen", most <= 2, tokens.free.load(Ordering::SeqCst), tokens.event.total_listeners());
}

/// A listener that is notified and ends unheard, beside one that waits: only what the first hands on wakes the second.
fn given_up() {
    for n in 0..200 {
        let event = Arc::new(Event::new());
        let (first, second) = (event.listen(), event.listen());
        let told = Arc::new(AtomicBool::new(false));
        let (from, seen) = (event.clone(), told.clone());
        let telling = std::thread::spawn(move || {
            seen.store(true, Ordering::SeqCst);
            from.notify(1)
        });
        if n % 2 == 0 {
            while !told.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
        }
        drop(first);
        if second.wait_timeout(Duration::from_secs(20)).is_none() {
            println!("lost");
            std::process::exit(1);
        }
        telling.join().unwrap();
    }
    println!("handed on");
}

#[tokio::main]
async fn main() {
    order();
    handed_on();
    waiting();
    threads();
    given_up();

    let over = watched();
    let tokens = Arc::new(Tokens { free: AtomicUsize::new(1), event: Event::new() });
    let tasks: Vec<_> = (0..6)
        .map(|_| {
            let tokens = tokens.clone();
            tokio::spawn(async move {
                for _ in 0..100 {
                    tokens.take_async().await;
                    tokio::task::yield_now().await;
                    tokens.give();
                }
            })
        })
        .collect();
    for task in tasks {
        task.await.unwrap();
    }
    over.store(true, Ordering::SeqCst);
    println!("tasks: {} free, {} listen", tokens.free.load(Ordering::SeqCst), tokens.event.total_listeners());
}
