//! A block per type whose type argument is a reference, as regex-syntax's
//! `NestLimiter<&Parser>`: Blood names no `impl` of it, so its methods are called as functions.
use std::borrow::Borrow;

struct Parser {
    limit: u32,
}

struct Owner<'s, P> {
    parser: P,
    pattern: &'s str,
}

struct Limiter<'p, 's, P> {
    p: &'p Owner<'s, P>,
    depth: u32,
}

trait Visitor {
    fn visit_pre(&mut self, at: u32) -> Result<(), u32>;

    fn visit_post(&mut self, at: u32) -> u32 {
        at * 10
    }
}

impl<'p, 's, P: Borrow<Parser>> Limiter<'p, 's, P> {
    fn new(p: &'p Owner<'s, P>) -> Limiter<'p, 's, P> {
        Limiter { p, depth: 0 }
    }

    fn increment(&mut self, at: u32) -> Result<(), u32> {
        if self.depth >= self.p.parser.borrow().limit {
            return Err(at);
        }
        self.depth += 1;
        Ok(())
    }
}

impl<'p, 's, P: Borrow<Parser>> Visitor for Limiter<'p, 's, P> {
    fn visit_pre(&mut self, at: u32) -> Result<(), u32> {
        self.increment(at)
    }
}

fn walk<V: Visitor>(mut v: V) -> u32 {
    for i in 0..5 {
        if let Err(at) = v.visit_pre(i) {
            return at;
        }
    }
    v.visit_post(9)
}

impl<'s, P: Borrow<Parser>> Owner<'s, P> {
    fn check(&self) -> u32 {
        walk(Limiter::new(self)) + self.pattern.len() as u32 + self.parser.borrow().limit
    }
}

fn main() {
    let parser = Parser { limit: 3 };
    let lent = Owner { parser: &parser, pattern: "ab" };
    println!("{}", lent.check());
    let held = Owner { parser: Parser { limit: 7 }, pattern: "abc" };
    println!("{}", held.check());
}
