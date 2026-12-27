//! A blanket's method that answers a type written once per argument, as aws-smithy-runtime's `fn maybe_timeout(self, ..)
//! -> MaybeTimeoutFuture<Self>` of `impl<T: Future> MaybeTimeout<T> for T`: the trait cannot name that type, so each call has
//! a function of its own.
pub trait Work {
    fn run(&mut self) -> u32;
}

/// Written per argument, as it holds itself.
pub enum MaybeCounted<W> {
    Counted { work: W, limit: u32 },
    Plain { work: W },
    Again { before: Box<MaybeCounted<W>>, more: u32 },
}

impl<W: Work> MaybeCounted<W> {
    fn go(self) -> Result<u32, u32> {
        match self {
            MaybeCounted::Counted { mut work, limit } => {
                let got = work.run();
                if got > limit { Err(limit) } else { Ok(got) }
            }
            MaybeCounted::Plain { mut work } => Ok(work.run()),
            MaybeCounted::Again { before, more } => before.go().map(|n| n + more),
        }
    }
}

pub trait Maybe<W>: Sized {
    fn maybe(self, limit: Option<u32>) -> MaybeCounted<Self>;
}

impl<W> Maybe<W> for W
where
    W: Work,
{
    fn maybe(self, limit: Option<u32>) -> MaybeCounted<Self> {
        match limit {
            Some(limit) => MaybeCounted::Again { before: Box::new(MaybeCounted::Counted { work: self, limit }), more: 100 },
            None => MaybeCounted::Plain { work: self },
        }
    }
}

struct Double(u32);

impl Work for Double {
    fn run(&mut self) -> u32 {
        self.0 *= 2;
        self.0
    }
}

struct Length {
    text: String,
}

impl Work for Length {
    fn run(&mut self) -> u32 {
        self.text.push('!');
        self.text.len() as u32
    }
}

/// Has the trait by the blanket too, and nothing asks it.
struct Idle;

impl Work for Idle {
    fn run(&mut self) -> u32 {
        0
    }
}

fn main() {
    println!("{:?}", Double(4).maybe(Some(10)).go());
    println!("{:?}", Double(6).maybe(Some(10)).go());
    println!("{:?}", Double(6).maybe(None).go());
    println!("{:?}", Length { text: "four".to_string() }.maybe(Some(3)).go());
    println!("{:?}", Length { text: "four".to_string() }.maybe(None).go());
    println!("{}", Idle.run());
}
