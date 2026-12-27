//! A body behind a `dyn Body<Data = String, Error = String>`, one of whose kinds waits by a boxed `dyn Future<Output = ()>`, while
//! another future keeps such a body: aws-smithy's `SdkBody`, `BoxBody` and `MinimumThroughputDownloadBody<B>`, the last
//! with an empty `impl Unpin`. The future that keeps a body answers something else and is never that `dyn Future`.
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

pub trait Body {
    type Data;
    type Error;
    fn next(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<Self::Data, Self::Error>>>;
}

pub struct BoxBody {
    inner: Box<dyn Body<Data = String, Error = String>>,
}

impl Body for BoxBody {
    type Data = String;
    type Error = String;
    fn next(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<String, String>>> {
        self.inner.next(cx)
    }
}

pub struct SdkBody {
    inner: Option<BoxBody>,
}

impl Body for SdkBody {
    type Data = String;
    type Error = String;
    fn next(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<String, String>>> {
        match &mut self.inner {
            Some(inner) => inner.next(cx),
            None => Poll::Ready(None),
        }
    }
}

/// Ready at once, or once it has been asked `left` times.
struct Later {
    left: u32,
}

impl Future for Later {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.left == 0 {
            return Poll::Ready(());
        }
        self.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

pub struct Sleep {
    of: Pin<Box<dyn Future<Output = ()>>>,
}

pub struct Slow<B> {
    inner: B,
    sleep: Option<Sleep>,
}

impl<B> Unpin for Slow<B> {}

impl<B: Body<Data = String, Error = String>> Body for Slow<B> {
    type Data = String;
    type Error = String;
    fn next(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<String, String>>> {
        if let Some(sleep) = &mut self.sleep {
            match sleep.of.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(()) => println!("slept"),
            }
        }
        self.sleep = None;
        self.inner.next(cx)
    }
}

struct Lines {
    all: Vec<String>,
}

impl Body for Lines {
    type Data = String;
    type Error = String;
    fn next(&mut self, _cx: &mut Context<'_>) -> Poll<Option<Result<String, String>>> {
        match self.all.pop() {
            Some(line) if line.is_empty() => Poll::Ready(Some(Err("empty".to_string()))),
            Some(line) => Poll::Ready(Some(Ok(line))),
            None => Poll::Ready(None),
        }
    }
}

/// A future that keeps a body, and answers how much was in it.
struct Whole {
    body: SdkBody,
    seen: usize,
}

impl Future for Whole {
    type Output = Result<usize, String>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<usize, String>> {
        loop {
            match self.body.next(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => return Poll::Ready(Ok(self.seen)),
                Poll::Ready(Some(Ok(line))) => {
                    println!("{line}");
                    self.seen += line.len();
                }
                Poll::Ready(Some(Err(e))) => return Poll::Ready(Err(e)),
            }
        }
    }
}

struct Quiet;

impl Wake for Quiet {
    fn wake(self: Arc<Self>) {}
}

fn body(all: &[&str]) -> SdkBody {
    let lines = Lines { all: all.iter().map(|s| s.to_string()).collect() };
    SdkBody { inner: Some(BoxBody { inner: Box::new(lines) }) }
}

fn slowed(body: SdkBody, left: u32) -> SdkBody {
    let slow = Slow { inner: body, sleep: Some(Sleep { of: Box::pin(Later { left }) }) };
    SdkBody { inner: Some(BoxBody { inner: Box::new(slow) }) }
}

fn run(body: SdkBody) -> Result<usize, String> {
    let waker = Waker::from(Arc::new(Quiet));
    let mut cx = Context::from_waker(&waker);
    let mut whole = Whole { body, seen: 0 };
    let mut turns = 0;
    loop {
        turns += 1;
        if let Poll::Ready(answer) = Pin::new(&mut whole).poll(&mut cx) {
            println!("{turns} turns");
            return answer;
        }
    }
}

fn main() {
    println!("{:?}", run(body(&["one", "two"])));
    println!("{:?}", run(slowed(body(&["one", "three"]), 2)));
    println!("{:?}", run(slowed(slowed(body(&["", "last"]), 1), 3)));
    println!("{:?}", run(SdkBody { inner: None }));
}
