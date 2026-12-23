//! A default method whose bounds name the trait's own associated types, for a generic implementer.
trait Parser {
    type Output;
    type Error;
    fn parse(&self, input: u32) -> Result<Self::Output, Self::Error>;

    fn and_then<G>(&self, g: &G, input: u32) -> Result<G::Output, Self::Error>
    where
        G: Parser<Error = Self::Error>,
    {
        match self.parse(input) {
            Ok(_) => g.parse(input),
            Err(e) => Err(e),
        }
    }
}

struct Small {
    limit: u32,
}

impl Parser for Small {
    type Output = u32;
    type Error = u8;
    fn parse(&self, input: u32) -> Result<u32, u8> {
        if input < self.limit { Ok(input) } else { Err(1) }
    }
}

struct Wrapped<P>(P);

impl<P: Parser> Parser for Wrapped<P> {
    type Output = P::Output;
    type Error = P::Error;
    fn parse(&self, input: u32) -> Result<P::Output, P::Error> {
        self.0.parse(input)
    }
}

fn main() {
    let a = Wrapped(Small { limit: 10 });
    let b = Small { limit: 5 };
    println!("{:?} {:?}", a.and_then(&b, 3), a.and_then(&b, 7));
    println!("{:?}", b.and_then(&a, 9));
}
