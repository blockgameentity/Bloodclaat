//@ gaps-in: futures-channel futures-core
// The channels of `futures-channel` with many senders: the bound and who waits for it, both ends dropped, and a race of senders.
use futures_channel::mpsc;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

const ROUNDS: u64 = 2_000;
const SENDERS: u64 = 3;

struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Room for one more, waited for.
struct Room<'a>(&'a mut mpsc::Sender<u64>);

impl Future for Room<'_> {
    type Output = bool;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        self.0.poll_ready(cx).map(|ready| ready.is_ok())
    }
}

struct Told(u32);

impl Drop for Told {
    fn drop(&mut self) {
        println!("{} ends", self.0);
    }
}

#[tokio::main]
async fn main() {
    // Two in the buffer and one for each sender, which then waits.
    let (mut tx, mut rx) = mpsc::channel::<u32>(2);
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker = Waker::from(count.clone());
    let mut cx = Context::from_waker(&waker);
    for n in 0..5 {
        match tx.try_send(n) {
            Ok(()) => println!("{n} sent"),
            Err(e) => println!("{n} full: {} closed: {} {}", e.is_full(), e.is_disconnected(), e.into_inner()),
        }
    }
    println!("full: {}", tx.poll_ready(&mut cx).is_pending());
    let mut second = tx.clone();
    println!("{:?} {:?}", second.try_send(10).is_ok(), second.try_send(11).is_ok());
    println!("{:?} woken {}", rx.try_recv(), count.0.load(Ordering::SeqCst));
    println!("{:?} woken {}", rx.try_recv(), count.0.load(Ordering::SeqCst));
    println!("{} woken {}", tx.poll_ready(&mut cx).is_ready(), count.0.load(Ordering::SeqCst));
    println!("{}", tx.same_receiver(&second));
    drop(tx);
    println!("closed: {}", second.is_closed());
    drop(second);
    println!("{:?} {:?} {:?}", rx.try_recv(), rx.try_recv(), rx.try_recv());

    // The receiver goes: a send is refused, and what lay there ends.
    let (mut tx, rx) = mpsc::channel::<Told>(4);
    println!("{} {}", tx.try_send(Told(1)).is_ok(), tx.try_send(Told(2)).is_ok());
    drop(rx);
    println!("closed: {}", tx.is_closed());
    println!("{:?}", tx.try_send(Told(3)).map_err(|e| e.is_disconnected()));

    // One sender that waits for room.
    let (mut tx, mut rx) = mpsc::channel::<u64>(1);
    let sending = tokio::spawn(async move {
        for n in 0..200u64 {
            assert!(Room(&mut tx).await);
            tx.start_send(n).unwrap();
        }
    });
    let mut got = Vec::new();
    while let Ok(n) = rx.recv().await {
        got.push(n);
    }
    sending.await.unwrap();
    println!("{} in order: {}", got.len(), got.windows(2).all(|w| w[0] < w[1]));

    // Many senders: each one's stay in order, and none is lost. Now and then all are awaited, so that the receiver sleeps.
    let (tx, mut rx) = mpsc::unbounded::<(u64, u64)>();
    let turn = Arc::new(AtomicUsize::new(0));
    let senders: Vec<_> = (0..SENDERS)
        .map(|who| {
            let tx = tx.clone();
            let turn = turn.clone();
            thread::spawn(move || {
                for round in 1..=ROUNDS {
                    while (turn.load(Ordering::Acquire) as u64) < round {
                        // Spinning would keep the processor from the thread it waits for.
                        thread::yield_now();
                    }
                    tx.unbounded_send((who, round)).unwrap();
                }
            })
        })
        .collect();
    drop(tx);
    let mut last = [0u64; SENDERS as usize];
    let (mut ordered, mut slow) = (true, 0);
    for round in 1..=ROUNDS {
        let start = Instant::now();
        turn.store(round as usize, Ordering::Release);
        for _ in 0..SENDERS {
            let (who, n) = rx.recv().await.unwrap();
            ordered &= n == last[who as usize] + 1;
            last[who as usize] = n;
        }
        // A lost wake costs its round a second or more. A busy machine may hold up a few.
        slow += (start.elapsed() > Duration::from_millis(900)) as u32;
    }
    for sender in senders {
        sender.join().unwrap();
    }
    println!("{last:?} ordered: {ordered} lost none: {} {:?}", slow < 5, rx.recv().await);
}
