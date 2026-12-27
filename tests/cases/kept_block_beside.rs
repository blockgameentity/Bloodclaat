//@ gap: a `poll` of what may be an async block or a receiver, or beside one, whose `Pending` is not handed straight on
// Which of two kept blocks is ready first: they would run one after the other.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct First<A, B> {
    a: A,
    b: B,
}

impl<A: Future + Unpin, B: Future<Output = A::Output> + Unpin> Future for First<A, B> {
    type Output = A::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<A::Output> {
        if let Poll::Ready(v) = Pin::new(&mut self.a).poll(cx) {
            return Poll::Ready(v);
        }
        Pin::new(&mut self.b).poll(cx)
    }
}

struct Held<F> {
    f: Pin<Box<F>>,
}

impl<F: Future> Future for Held<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        self.f.as_mut().poll(cx)
    }
}

fn held<F: Future>(f: F) -> Held<F> {
    Held { f: Box::pin(f) }
}

async fn never() -> u32 {
    std::future::pending::<u32>().await
}

fn main() {
    if std::env::args().count() > 100 {
        let mut cx = Context::from_waker(Waker::noop());
        let mut both = First { a: held(async move { never().await }), b: held(async move { 5 }) };
        println!("{:?}", Pin::new(&mut both).poll(&mut cx));
    }
    println!("done");
}
