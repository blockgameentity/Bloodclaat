//! A `&mut` as a struct's type argument, through which nothing is written: what changes sits in cells
//! of the caller's own value.

use std::borrow::Borrow;
use std::cell::Cell;

struct Config {
    steps: Cell<u32>,
    limit: u32,
}

struct Reader<'s, P> {
    config: P,
    text: &'s str,
}

struct Limiter<'p, 's, P> {
    reader: &'p Reader<'s, P>,
    depth: u32,
}

impl<'s, P: Borrow<Config>> Reader<'s, P> {
    fn new(config: P, text: &'s str) -> Reader<'s, P> {
        Reader { config, text }
    }

    fn config(&self) -> &Config {
        self.config.borrow()
    }

    fn run(&self) -> u32 {
        let mut limiter = Limiter::new(self);
        for _ in self.text.chars() {
            limiter.enter();
        }
        limiter.depth
    }
}

impl<'p, 's, P: Borrow<Config>> Limiter<'p, 's, P> {
    fn new(reader: &'p Reader<'s, P>) -> Limiter<'p, 's, P> {
        Limiter { reader, depth: 0 }
    }

    fn enter(&mut self) {
        let config = self.reader.config();
        config.steps.set(config.steps.get() + 1);
        if self.depth < config.limit {
            self.depth += 1;
        }
    }
}

fn parse(config: &mut Config, text: &str) -> u32 {
    Reader::new(config, text).run()
}

pub fn run() -> String {
    let mut config = Config { steps: Cell::new(0), limit: 3 };
    let first = parse(&mut config, "abcde");
    let second = parse(&mut config, "fg");
    format!("{first} {second} {}", config.steps.get())
}
