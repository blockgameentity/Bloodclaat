// `.await` of futures with a `poll` of their own: one that is ready at once, one that wakes itself, and one
// that sleeps until another thread wakes it.
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

struct Yield {
    left: u32,
}

impl Future for Yield {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.left == 0 {
            return Poll::Ready("yielded");
        }
        self.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

#[derive(Default)]
struct Shared {
    value: Option<String>,
    waker: Option<Waker>,
}

/// A value that another thread puts in.
struct Slot(Arc<Mutex<Shared>>);

impl Future for Slot {
    type Output = String;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<String> {
        let mut shared = self.0.lock().unwrap();
        match shared.value.take() {
            Some(value) => Poll::Ready(value),
            None => {
                shared.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

struct Told(&'static str);

impl Drop for Told {
    fn drop(&mut self) {
        println!("{} is gone", self.0);
    }
}

/// Ends when it has answered, not before.
struct Guarded {
    told: Told,
    asked: u32,
}

impl Future for Guarded {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.asked += 1;
        println!("{} asked {}", self.told.0, self.asked);
        if self.asked == 3 {
            Poll::Ready(self.asked)
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn both<A: Future<Output = u32>, B: Future<Output = u32>>(a: A, b: B) -> u32 {
    a.await + b.await
}

#[tokio::main]
async fn main() {
    println!("{}", Yield { left: 0 }.await);
    println!("{}", Yield { left: 3 }.await);

    let shared = Arc::new(Mutex::new(Shared::default()));
    let giver = shared.clone();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        let mut shared = giver.lock().unwrap();
        shared.value = Some("given".to_string());
        if let Some(waker) = shared.waker.take() {
            waker.wake();
        }
    });
    let text = Slot(shared).await;
    thread.join().unwrap();
    println!("{text} {}", text.len());

    let n = Guarded { told: Told("first"), asked: 0 }.await;
    println!("answered {n}");
    let sum = both(Guarded { told: Told("second"), asked: 1 }, Guarded { told: Told("third"), asked: 2 }).await;
    println!("sum {sum}");
    let mut kept = Yield { left: 2 };
    println!("{}", (&mut kept).await);
    println!("{}", kept.left);
}
