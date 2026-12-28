//@ gap: Either.fill: bytes lent by a reader that an enum holds, out of a method that changes it
// An enum over two readers that hands on the bytes the one inside lends: Blood changes what an arm
// binds only as a copy, which can lend nothing.
trait Filled {
    fn fill(&mut self, budget: &mut u32) -> Result<&[u8], String>;
}

struct Bytes {
    data: Vec<u8>,
}

impl Filled for Bytes {
    fn fill(&mut self, budget: &mut u32) -> Result<&[u8], String> {
        *budget -= 1;
        Ok(&self.data)
    }
}

enum Either<A, B> {
    Left(A),
    Right(B),
}

impl<A: Filled, B: Filled> Filled for Either<A, B> {
    fn fill(&mut self, budget: &mut u32) -> Result<&[u8], String> {
        match self {
            Either::Left(x) => x.fill(budget),
            Either::Right(x) => x.fill(budget),
        }
    }
}

fn main() {
    let mut budget = 5;
    let mut left: Either<Bytes, Bytes> = Either::Left(Bytes { data: vec![1, 2] });
    println!("{:?}", left.fill(&mut budget));
    let mut right: Either<Bytes, Bytes> = Either::Right(Bytes { data: vec![] });
    println!("{:?} {budget}", right.fill(&mut budget).map(|b| b.len()));
}
