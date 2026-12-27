// Impls whose `where` names a trait with associated types that neither the type nor the body has a use for, as the
// Debug of tower's `State<S: Service<Req>, Req>` and futures' `FusedStream for Inspect`.
use std::fmt;

trait Service<Req> {
    type Response;
    type Error;
    type Future;
    fn call(&mut self, req: Req) -> Self::Future;
    fn finish(future: Self::Future) -> Result<Self::Response, Self::Error>;
}

#[derive(Debug)]
struct Oneshot<S: Service<Req>, Req> {
    state: State<S, Req>,
}

enum State<S: Service<Req>, Req> {
    NotReady { svc: S, req: Option<Req> },
    Called { fut: S::Future },
    Done,
}

impl<S, Req> fmt::Debug for State<S, Req>
where
    S: Service<Req> + fmt::Debug,
    Req: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            State::NotReady { svc, req: Some(req) } => f.debug_tuple("State::NotReady").field(svc).field(req).finish(),
            State::NotReady { req: None, .. } => unreachable!(),
            State::Called { .. } => f.debug_tuple("State::Called").field(&"S::Future").finish(),
            State::Done => f.debug_tuple("State::Done").finish(),
        }
    }
}

impl<S: Service<Req>, Req> Oneshot<S, Req> {
    fn step(self) -> Self {
        let state = match self.state {
            State::NotReady { mut svc, req } => State::Called { fut: svc.call(req.unwrap()) },
            State::Called { fut } => {
                let _ = S::finish(fut);
                State::Done
            }
            State::Done => State::Done,
        };
        Oneshot { state }
    }
}

#[derive(Debug)]
struct Double(u32);

impl Service<u32> for Double {
    type Response = u64;
    type Error = String;
    type Future = u64;
    fn call(&mut self, req: u32) -> u64 {
        self.0 as u64 * req as u64
    }
    fn finish(future: u64) -> Result<u64, String> {
        println!("finish {future:?}");
        Ok(future)
    }
}

trait Stream {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

trait FusedStream: Stream {
    fn is_terminated(&self) -> bool;
}

trait Apply<A> {
    type Output;
    fn apply(&mut self, a: A) -> Self::Output;
}

struct Twice;

impl Apply<u8> for Twice {
    type Output = u32;
    fn apply(&mut self, a: u8) -> u32 {
        a as u32 * 2
    }
}

struct Map<St, F> {
    stream: St,
    f: F,
}

impl<St: Stream, F: Apply<St::Item>> Stream for Map<St, F> {
    type Item = F::Output;
    fn next(&mut self) -> Option<F::Output> {
        let one = self.stream.next()?;
        Some(self.f.apply(one))
    }
}

impl<St: FusedStream, F: Apply<St::Item>> FusedStream for Map<St, F> {
    fn is_terminated(&self) -> bool {
        self.stream.is_terminated()
    }
}

struct Count(u8);

impl Stream for Count {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl FusedStream for Count {
    fn is_terminated(&self) -> bool {
        self.0 == 0
    }
}

fn drain<S: FusedStream>(mut s: S) -> usize {
    let mut n = 0;
    while !s.is_terminated() {
        n += s.next().is_some() as usize;
    }
    n
}

struct Callback<T, U> {
    sent: Vec<(T, U)>,
}

impl<T, U> Callback<T, U> {
    fn send(&mut self, with: T, answer: U) -> usize {
        self.sent.push((with, answer));
        self.sent.len()
    }
}

struct Client<B> {
    rest: Vec<B>,
    callback: Callback<Vec<B>, u16>,
}

trait Dispatch {
    fn answer(&mut self, status: u16) -> usize;
}

impl<B: Stream> Dispatch for Client<B> {
    fn answer(&mut self, status: u16) -> usize {
        let one = std::mem::take(&mut self.rest);
        self.callback.send(one, status)
    }
}

fn main() {
    let mut client = Client { rest: vec![Count(2)], callback: Callback { sent: vec![] } };
    println!("{} {} {}", client.answer(200), client.answer(404), client.callback.sent[0].0.len());
    let one = Oneshot { state: State::NotReady { svc: Double(2), req: Some(21) } };
    println!("{one:?}");
    let one = one.step();
    println!("{one:?}");
    println!("{:?}", one.step());
    println!("{}", drain(Map { stream: Count(3), f: Twice }));
}
