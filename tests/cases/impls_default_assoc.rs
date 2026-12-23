//! Default methods of a generic trait on a generic implementation: they name the trait's parameter,
//! and associated types the implementation's bounds fix.
trait Parser<Input> {
    type Output;
    type Error;
    fn process(&self, i: Input) -> Result<Self::Output, Self::Error>;

    fn and<G: Parser<Input, Error = Self::Error>>(self, g: G) -> Both<Self, G>
    where
        Self: Sized,
    {
        Both { f: self, g }
    }

    fn run_all(&self, inputs: [Input; 3]) -> usize
    where
        Input: Copy,
    {
        let good = |i: Input| -> Vec<Self::Output> { keep::<Self::Output>(self.process(i).ok()) };
        inputs.iter().map(|i| good(*i).len()).sum()
    }
}

struct Both<F, G> {
    f: F,
    g: G,
}

fn keep<T>(x: Option<T>) -> Vec<T> {
    x.into_iter().collect()
}

struct Lit(u32);

impl Parser<u32> for Lit {
    type Output = u32;
    type Error = u8;
    fn process(&self, i: u32) -> Result<u32, u8> {
        if i >= self.0 { Ok(i - self.0) } else { Err(1) }
    }
}

struct Wrap<F> {
    inner: F,
}

impl<I, O, E, F: Parser<I, Output = O, Error = E>> Parser<I> for Wrap<F> {
    type Output = O;
    type Error = E;
    fn process(&self, i: I) -> Result<O, E> {
        self.inner.process(i)
    }
}

struct Or<F, G> {
    f: F,
    g: G,
}

/// Its associated types are those of a parameter, which the bounds fix.
impl<I: Copy, O, E, F: Parser<I, Output = O, Error = E>, G: Parser<I, Output = O, Error = E>>
    Parser<I> for Or<F, G>
{
    type Output = <F as Parser<I>>::Output;
    type Error = <F as Parser<I>>::Error;
    fn process(&self, i: I) -> Result<Self::Output, Self::Error> {
        self.f.process(i).or_else(|_| self.g.process(i))
    }
}

trait Feed {
    type Token;
    fn feed(&self, take: impl Fn(Self::Token) -> u32) -> u32;
}

impl Feed for Lit {
    type Token = u32;
    fn feed(&self, take: impl Fn(Self::Token) -> u32) -> u32 {
        take(self.0)
    }
}

fn main() {
    println!("{}", Lit(6).feed(|n| n + 1));
    let either = Or { f: Lit(8), g: Lit(1) };
    println!("{:?} {:?}", either.process(9), either.process(3));
    let both = Wrap { inner: Lit(2) }.and(Lit(5));
    println!("{:?} {:?}", both.f.process(7), both.g.process(3));
    println!("{}", Lit(2).run_all([1, 4, 9]));
}
