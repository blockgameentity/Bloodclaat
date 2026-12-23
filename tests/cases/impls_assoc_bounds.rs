//! Associated types of a parameter: passed on by a wrapper's impl, named by a default method's bounds,
//! fixed by a bound, and named in the signature of a trait with a parameter.
trait Stream {
    type Token;
    type Slice;
    fn next_slice(&mut self, n: usize) -> Self::Slice;
    fn peek(&self) -> Option<Self::Token>;
}

struct Bytes {
    at: usize,
}

impl Stream for Bytes {
    type Token = u8;
    type Slice = usize;
    fn next_slice(&mut self, n: usize) -> usize {
        self.at += n;
        n
    }
    fn peek(&self) -> Option<u8> {
        Some(self.at as u8)
    }
}

struct Located<I> {
    input: I,
}

impl<I: Stream> Stream for Located<I> {
    type Token = I::Token;
    type Slice = I::Slice;
    fn next_slice(&mut self, n: usize) -> Self::Slice {
        self.input.next_slice(n)
    }
    fn peek(&self) -> Option<Self::Token> {
        self.input.peek()
    }
}

fn first<I: Stream<Token = u8>>(input: &mut I) -> u8 {
    let t: Option<I::Token> = input.peek();
    t.unwrap_or(0)
}

trait Fallible {
    type Error;
    fn fail(&self) -> Self::Error;
}

trait Verify<C: Fallible> {
    fn verify(&self, context: &C) -> Result<(), C::Error>;
}

struct Context;

impl Fallible for Context {
    type Error = u32;
    fn fail(&self) -> u32 {
        7
    }
}

struct Even(u32);

impl Verify<Context> for Even {
    fn verify(&self, context: &Context) -> Result<(), u32> {
        if self.0 % 2 == 0 { Ok(()) } else { Err(context.fail()) }
    }
}

/// Translated, though Blood cannot call through it.
struct Odd;

impl<C: Fallible> Verify<C> for Odd {
    fn verify(&self, context: &C) -> Result<(), C::Error> {
        Err(context.fail())
    }
}

fn main() {
    let mut l = Located { input: Bytes { at: 5 } };
    println!("{} {}", l.next_slice(2), first(&mut l));
    println!("{:?} {:?}", Even(2).verify(&Context), Even(3).verify(&Context));
}
