// What `pin_project_lite` writes for a struct and an enum: a struct of pinned borrows of the fields.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker, ready};

struct Countdown(u32);

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        if self.0 == 0 { return Poll::Ready(7) }
        self.0 -= 1;
        Poll::Pending
    }
}

struct Then<A, B> {
    first: Option<A>,
    second: B,
    sum: u32,
}

struct ThenProjection<'p, A, B> {
    first: Pin<&'p mut Option<A>>,
    second: Pin<&'p mut B>,
    sum: &'p mut u32,
}

impl<A, B> Then<A, B> {
    fn project<'p>(self: Pin<&'p mut Self>) -> ThenProjection<'p, A, B> {
        unsafe {
            let Self { first, second, sum } = self.get_unchecked_mut();
            ThenProjection { first: Pin::new_unchecked(first), second: Pin::new_unchecked(second), sum }
        }
    }
}

impl<A: Future<Output = u32>, B: Future<Output = u32>> Future for Then<A, B> {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let mut this = self.project();
        if let Some(first) = this.first.as_mut().as_pin_mut() {
            *this.sum += ready!(first.poll(cx));
            this.first.set(None);
        }
        let second = ready!(this.second.poll(cx));
        Poll::Ready(*this.sum + second)
    }
}

enum Either<A, B> {
    Left { a: A, asked: u32 },
    Right { b: B },
    Empty,
}

enum EitherProjection<'p, A, B> {
    Left { a: Pin<&'p mut A>, asked: &'p mut u32 },
    Right { b: Pin<&'p mut B> },
    Empty,
}

impl<A, B> Either<A, B> {
    fn project<'p>(self: Pin<&'p mut Self>) -> EitherProjection<'p, A, B> {
        unsafe {
            match self.get_unchecked_mut() {
                Self::Left { a, asked } => EitherProjection::Left { a: Pin::new_unchecked(a), asked },
                Self::Right { b } => EitherProjection::Right { b: Pin::new_unchecked(b) },
                Self::Empty => EitherProjection::Empty,
            }
        }
    }
}

impl<A: Future<Output = u32>, B: Future<Output = u32>> Future for Either<A, B> {
    type Output = Option<u32>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<u32>> {
        match self.project() {
            EitherProjection::Left { a, asked } => {
                *asked += 1;
                let n = ready!(a.poll(cx));
                Poll::Ready(Some(n * 100 + *asked))
            }
            EitherProjection::Right { b } => b.poll(cx).map(Some),
            EitherProjection::Empty => Poll::Ready(None),
        }
    }
}

fn run<F: Future + Unpin>(mut f: F) -> (F::Output, u32) {
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 1;
    loop {
        if let Poll::Ready(v) = Pin::new(&mut f).poll(&mut cx) {
            return (v, polls);
        }
        polls += 1;
    }
}

fn main() {
    println!("{:?}", run(Then { first: Some(Countdown(2)), second: Countdown(3), sum: 1 }));
    println!("{:?}", run(Either::<Countdown, Countdown>::Left { a: Countdown(1), asked: 0 }));
    println!("{:?}", run(Either::<Countdown, Countdown>::Right { b: Countdown(4) }));
    println!("{:?}", run(Either::<Countdown, Countdown>::Empty));
}
