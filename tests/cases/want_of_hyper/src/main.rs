//! The crate by which hyper's client asks its connection for the next request, over the lock of try-lock: what the giver
//! sees of the taker, who wakes whom, and what is left when one of them is gone. hyper's connection polls its giver.
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::Ordering::{AcqRel, Release};
use std::task::{Context, Poll, Waker};
use std::time::Duration;
use tokio::sync::mpsc;
use try_lock::TryLock;
use want::Giver;

/// Gives whenever it is asked to, until the taker is gone.
struct Connection {
    giver: Giver,
    given: u32,
    out: mpsc::UnboundedSender<u32>,
}

impl Future for Connection {
    type Output = (u32, bool);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<(u32, bool)> {
        loop {
            match self.giver.poll_want(cx) {
                Poll::Ready(Ok(())) => {
                    self.giver.give();
                    self.given += 1;
                    let given = self.given;
                    let _ = self.out.send(given);
                }
                Poll::Ready(Err(_)) => return Poll::Ready((self.given, self.giver.is_canceled())),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

fn locks() {
    let own = TryLock::new(vec![1, 2]);
    println!("{:?}", own);
    let held = own.try_lock();
    println!("{} {:?}", held.is_some(), own);
    drop(held);
    println!("{:?}", own.into_inner());

    let lock = Arc::new(TryLock::new(vec![1, 2]));
    {
        let mut held = lock.try_lock().unwrap();
        held.push(3);
        println!("{} {}", held.len(), lock.try_lock().is_none());
        let other = lock.clone();
        let seen = std::thread::spawn(move || other.try_lock_explicit(AcqRel, Release).is_none());
        println!("held elsewhere too: {}", seen.join().unwrap());
    }
    println!("{:?}", lock.try_lock_explicit(AcqRel, Release).map(|l| l.len()));
}

fn by_hand() {
    let mut cx = Context::from_waker(Waker::noop());
    let (mut giver, mut taker) = want::new();
    println!("{:?} {:?} {} {}", giver, taker, giver.is_wanting(), giver.give());
    println!("{}", giver.poll_want(&mut cx).is_pending());
    taker.want();
    let asked = matches!(giver.poll_want(&mut cx), Poll::Ready(Ok(())));
    println!("{:?} {} {}", giver, giver.is_wanting(), asked);
    println!("{} {} {}", giver.give(), giver.give(), giver.is_wanting());
    let shared = giver.shared();
    let other = shared.clone();
    drop(taker);
    println!("{:?} {} {}", other, other.is_canceled(), shared.is_wanting());

    let (mut giver, mut taker) = want::new();
    taker.cancel();
    let refused = matches!(giver.poll_want(&mut cx), Poll::Ready(Err(_)));
    println!("{} {:?} {}", giver.is_canceled(), giver, refused);
}

#[tokio::main]
async fn main() {
    locks();
    by_hand();
    // Many turns between two tasks: where a wake is lost, the wait for the next one ends in "lost".
    let (giver, mut taker) = want::new();
    let (out, mut given) = mpsc::unbounded_channel();
    let connection = tokio::spawn(async move { Connection { giver, given: 0, out }.await });
    let mut sum = 0;
    for _ in 0..500 {
        taker.want();
        match tokio::time::timeout(Duration::from_secs(20), given.recv()).await {
            Ok(Some(n)) => sum += n,
            _ => {
                println!("lost");
                std::process::exit(1);
            }
        }
    }
    drop(taker);
    let (turns, closed) = connection.await.unwrap();
    println!("{sum} in {turns} turns, closed {closed}");
}
