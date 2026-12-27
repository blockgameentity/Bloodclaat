// `#[derive(Debug)]` on a struct whose field has a `Debug` written by hand under more bounds than the struct's, as
// tower's `Oneshot` and its `State`, and a type that hands a trait on to what is in it, bounded by that whole type, as
// futures' `Inspect` over its `Map`.
use std::fmt;

trait Service<Req> {
    type Answer;
    fn call(&mut self, req: Req) -> Self::Answer;
}

#[derive(Debug)]
struct Oneshot<S: Service<Req>, Req> {
    state: State<S, Req>,
}

enum State<S: Service<Req>, Req> {
    NotReady { svc: S, req: Option<Req> },
    Called { answer: S::Answer },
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
            State::Called { .. } => f.debug_tuple("State::Called").field(&"S::Answer").finish(),
            State::Done => f.debug_tuple("State::Done").finish(),
        }
    }
}

impl<S: Service<Req>, Req> Oneshot<S, Req> {
    fn new(svc: S, req: Req) -> Self {
        Oneshot { state: State::NotReady { svc, req: Some(req) } }
    }
    fn step(self) -> Self {
        let state = match self.state {
            State::NotReady { mut svc, req } => State::Called { answer: svc.call(req.unwrap()) },
            State::Called { answer } => {
                let _ = answer;
                State::Done
            }
            State::Done => State::Done,
        };
        Oneshot { state }
    }
}

#[derive(Debug)]
struct Double {
    times: u32,
}

impl Service<u32> for Double {
    type Answer = u32;
    fn call(&mut self, req: u32) -> u32 {
        self.times += 1;
        req * 2
    }
}

trait Fused {
    fn is_terminated(&self) -> bool;
}

struct Counter(u32);

impl Fused for Counter {
    fn is_terminated(&self) -> bool {
        self.0 == 0
    }
}

struct Map<St, F> {
    inner: St,
    #[allow(dead_code)]
    f: F,
}

impl<St: Fused, F> Fused for Map<St, F> {
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

struct InspectFn<F>(#[allow(dead_code)] F);

struct Inspect<St, F> {
    inner: Map<St, InspectFn<F>>,
}

impl<St, F> Fused for Inspect<St, F>
where
    Map<St, InspectFn<F>>: Fused,
{
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

fn main() {
    let one = Oneshot::new(Double { times: 0 }, 7);
    println!("{one:?}");
    let one = one.step();
    println!("{one:?}");
    println!("{:?}", one.step());
    for n in [0, 2] {
        let i = Inspect { inner: Map { inner: Counter(n), f: InspectFn(n) } };
        println!("{}", i.is_terminated());
    }
}
