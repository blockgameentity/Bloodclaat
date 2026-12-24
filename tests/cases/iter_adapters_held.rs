// Adapters that run no code, kept in fields: each is a list and a position.
use std::iter::{Chain, Copied, Flatten, Rev, Skip, Take};
use std::slice::Iter;

struct Held<'a> {
    chain: Chain<Iter<'a, u32>, Iter<'a, u32>>,
    copied: Copied<Iter<'a, u32>>,
    flat: Flatten<Iter<'a, Vec<u32>>>,
    rev: Rev<Iter<'a, u32>>,
    skip: Skip<Iter<'a, u32>>,
    take: Take<std::vec::IntoIter<u32>>,
}

struct Drained<'a> {
    rest: std::vec::Drain<'a, u32>,
}

impl<'a> Drained<'a> {
    fn one(&mut self) -> Option<u32> {
        self.rest.next()
    }
}

impl<'a> Held<'a> {
    fn step(&mut self) -> String {
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?}",
            self.chain.next(),
            self.copied.next(),
            self.flat.next(),
            self.rev.next(),
            self.skip.next(),
            self.take.next()
        )
    }
}

fn main() {
    let a = vec![1u32, 2];
    let b = vec![3u32, 4];
    let nested = vec![a.clone(), vec![], b.clone()];
    let mut h = Held {
        chain: a.iter().chain(b.iter()),
        copied: b.iter().copied(),
        flat: nested.iter().flatten(),
        rev: a.iter().rev(),
        skip: b.iter().skip(1),
        take: a.clone().into_iter().take(1),
    };
    println!("{}", h.step());
    println!("{}", h.step());
    println!("{}", h.step());
    println!("{}", h.chain.count() + h.flat.count());
    let mut v = vec![5u32, 6, 7, 8];
    {
        let mut d = Drained { rest: v.drain(1..3) };
        println!("{:?} {:?} {:?}", d.one(), d.one(), d.one());
    }
    println!("{v:?}");
}
