// One place for a waker that a task's own and a `Wake` of the program both come to: a future that is awaited, and polled by hand.
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

#[derive(Default)]
struct Shared {
    value: Option<String>,
    waker: Option<Waker>,
}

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

fn put(shared: &Mutex<Shared>, value: &str) {
    let waker = {
        let mut shared = shared.lock().unwrap();
        shared.value = Some(value.to_string());
        shared.waker.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for Count {
    fn drop(&mut self) {
        println!("ends after {}", self.0.load(Ordering::SeqCst));
    }
}

#[tokio::main]
async fn main() {
    let shared = Arc::new(Mutex::new(Shared::default()));

    let count = Arc::new(Count(AtomicUsize::new(0)));
    {
        let waker = Waker::from(count.clone());
        let mut cx = Context::from_waker(&waker);
        let mut slot = Slot(shared.clone());
        println!("{}", Pin::new(&mut slot).poll(&mut cx).is_pending());
        put(&shared, "by hand");
        println!("{:?} woken {}", Pin::new(&mut slot).poll(&mut cx), count.0.load(Ordering::SeqCst));
        println!("{}", Pin::new(&mut slot).poll(&mut cx).is_pending());
    }

    // The waker of the hand is still there, and the task's takes its place.
    let other = shared.clone();
    let puts = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        put(&other, "awaited");
    });
    println!("{}", Slot(shared.clone()).await);
    puts.await.unwrap();
    println!("woken {} held by {}", count.0.load(Ordering::SeqCst), Arc::strong_count(&count));

    for round in 0..200 {
        let other = shared.clone();
        let puts = tokio::spawn(async move { put(&other, &format!("round {round}")) });
        let got = Slot(shared.clone()).await;
        puts.await.unwrap();
        assert_eq!(got, format!("round {round}"));
    }
    println!("200 rounds");
}
