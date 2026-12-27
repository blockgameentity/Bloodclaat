// Futures polled by hand: `Poll`, `Pin` and `Context` as plain values, and a waker that counts.
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker, ready};

struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Ready after `left` polls.
struct Later {
    left: u32,
    value: String,
}

impl Future for Later {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<String> {
        if self.left == 0 {
            return Poll::Ready(std::mem::take(&mut self.value));
        }
        self.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Two in a row, the second begun when the first is done.
struct Both {
    first: Later,
    second: Later,
    got: Option<String>,
}

impl Future for Both {
    type Output = (String, usize);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.got.is_none() {
            let first = ready!(Pin::new(&mut self.first).poll(cx));
            self.got = Some(first);
        }
        match Pin::new(&mut self.second).poll(cx) {
            Poll::Ready(second) => {
                let mut whole = self.got.take().unwrap_or_default();
                whole.push_str(&second);
                let len = whole.len();
                Poll::Ready((whole, len))
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

fn parsed(text: &str) -> Poll<Result<u32, std::num::ParseIntError>> {
    if text.is_empty() { Poll::Pending } else { Poll::Ready(text.parse()) }
}

fn doubled(text: &str) -> Poll<Result<u32, std::num::ParseIntError>> {
    let n = ready!(parsed(text))?;
    Poll::Ready(Ok(n * 2))
}

fn main() {
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker: Waker = count.clone().into();
    let mut cx = Context::from_waker(&waker);
    let mut both = Both {
        first: Later { left: 2, value: "one".to_string() },
        second: Later { left: 1, value: "two".to_string() },
        got: None,
    };
    let mut rounds = 0;
    loop {
        rounds += 1;
        match Pin::new(&mut both).poll(&mut cx) {
            Poll::Ready((text, len)) => {
                println!("{text} {len} after {rounds}, woken {}", count.0.load(Ordering::SeqCst));
                break;
            }
            Poll::Pending => println!("pending"),
        }
    }
    println!("{:?} {:?} {}", doubled("21"), doubled(""), doubled("x").is_ready());
    println!("{:?}", parsed("4").map(|r| r.map(|n| n + 1)));
    println!("{:?} {}", parsed("4").map_ok(|n| n + 2), doubled("").is_pending());
    println!("{}", Poll::Ready(3) == Poll::<i32>::Ready(3));
}
