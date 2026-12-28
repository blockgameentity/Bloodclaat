//! A boxed `dyn Future` whose answer has no translation, in a program with another trait that has a `poll`: tower's `Drive`
//! beside a file that is opened. The `impl` for the async block is left out and says so; the `dyn` stops where it finds
//! one, and does not ask the other trait for it. What waits for another boxed future is translated.
//@ gap: type std::FileTimes
use std::fs::FileTimes;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

trait Drive<T> {
    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Option<T>>;
}

struct Counted {
    left: u32,
}

impl Drive<u32> for Counted {
    fn poll(&mut self, _: &mut Context<'_>) -> Poll<Option<u32>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        self.left -= 1;
        Poll::Ready(Some(self.left))
    }
}

type Times = Pin<Box<dyn Future<Output = Result<FileTimes, String>>>>;
type Number = Pin<Box<dyn Future<Output = Result<u32, String>>>>;

struct Opening {
    of: Times,
}

impl Opening {
    fn new(fails: bool) -> Opening {
        Opening { of: Box::pin(async move { if fails { Err("no times".to_string()) } else { Ok(FileTimes::new()) } }) }
    }
    fn done(&mut self, cx: &mut Context<'_>) -> bool {
        self.of.as_mut().poll(cx).is_ready()
    }
}

struct Adding {
    of: Number,
}

impl Adding {
    fn new(n: u32) -> Adding {
        Adding { of: Box::pin(async move { if n > 9 { Err(format!("{n} is too much")) } else { Ok(n + 1) } }) }
    }
    fn asked(&mut self, cx: &mut Context<'_>) -> Poll<Result<u32, String>> {
        self.of.as_mut().poll(cx)
    }
}

struct Quiet;

impl Wake for Quiet {
    fn wake(self: Arc<Self>) {}
}

fn main() {
    let waker = Waker::from(Arc::new(Quiet));
    let mut cx = Context::from_waker(&waker);
    let mut drive = Counted { left: 2 };
    while let Poll::Ready(Some(n)) = drive.poll(&mut cx) {
        println!("{n}");
    }
    for n in [4, 12] {
        let mut adding = Adding::new(n);
        println!("{:?}", adding.asked(&mut cx));
    }
    if std::env::args().count() > 5 {
        let mut opening = Opening::new(true);
        println!("{}", opening.done(&mut cx));
    }
}
