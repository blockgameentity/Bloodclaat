// A chain whose closure changes cells, given to a function that steps it by hand from either end.
use std::cell::RefCell;

struct Compiler {
    back: bool,
    made: RefCell<Vec<u32>>,
}

#[derive(Debug, Clone, Copy)]
struct Part {
    start: u32,
    end: u32,
}

impl Compiler {
    fn one(&self, n: u32) -> Result<Part, String> {
        self.made.borrow_mut().push(n);
        if n > 90 { Err(format!("{n} is too much")) } else { Ok(Part { start: n, end: n + 1 }) }
    }

    fn concat<I>(&self, mut it: I) -> Result<Part, String>
    where
        I: DoubleEndedIterator<Item = Result<Part, String>>,
    {
        let first = if self.back { it.next_back() } else { it.next() };
        let Part { start, mut end } = match first {
            Some(result) => result?,
            None => return self.one(0),
        };
        loop {
            let next = if self.back { it.next_back() } else { it.next() };
            let compiled = match next {
                Some(result) => result?,
                None => break,
            };
            self.made.borrow_mut().push(1000 + end);
            end = compiled.end;
        }
        Ok(Part { start, end })
    }

    fn alt<I>(&self, mut it: I) -> Result<Part, String>
    where
        I: Iterator<Item = Result<Part, String>>,
    {
        let first = match it.next() {
            None => return self.one(1),
            Some(result) => result?,
        };
        self.made.borrow_mut().push(500);
        let mut end = first.end;
        for result in it {
            let part = result?;
            self.made.borrow_mut().push(2000);
            end += part.end;
        }
        Ok(Part { start: first.start, end })
    }

    fn times(&self, n: u32) -> Result<Part, String> {
        let it = (0..n).map(|_| self.one(7));
        self.concat(it)
    }
}

fn main() {
    for back in [false, true] {
        let c = Compiler { back, made: RefCell::new(vec![]) };
        let words = vec![String::from("a"), String::from("bcd"), String::from("ef")];
        println!("{:?}", c.concat(words.iter().map(|w| c.one(w.len() as u32))));
        println!("{:?}", c.concat([1u32, 95, 3].iter().map(|n| c.one(*n))));
        println!("{:?}", c.concat(b"xy".iter().copied().map(|b| c.one((b - b'a') as u32))));
        println!("{:?}", c.times(3));
        println!("{:?}", c.times(0));
        println!("{:?}", c.alt(words.iter().map(|w| c.one(w.len() as u32))));
        println!("{:?}", c.alt([4u32, 99, 5].iter().map(|n| c.one(*n))));
        println!("{:?}", c.made.borrow());
    }
}
