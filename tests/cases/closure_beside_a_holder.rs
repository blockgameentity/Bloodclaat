//! A closure with captures, given beside a holder of a slice lent for writing: a parser's `read_atomically`, whose closures
//! read what they capture, and a reader whose closure writes a captured `u8`.
struct Parser<'a> {
    s: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn atomically<T, F: FnOnce(&mut Parser) -> Option<T>>(&mut self, cb: F) -> Option<T> {
        let pos = self.pos;
        let r = cb(self);
        if r.is_none() {
            self.pos = pos;
        }
        r
    }
    fn till_eof<T, F: FnOnce(&mut Parser) -> Option<T>>(&mut self, cb: F) -> Option<T> {
        self.atomically(|p| match cb(p) {
            Some(x) if p.pos == p.s.len() => Some(x),
            _ => None,
        })
    }
    fn char(&mut self) -> Option<char> {
        let r = *self.s.get(self.pos)? as char;
        self.pos += 1;
        Some(r)
    }
    fn given(&mut self, c: char) -> Option<char> {
        self.atomically(|p| match p.char() {
            Some(next) if next == c => Some(next),
            _ => None,
        })
    }
    fn digit(&mut self, radix: u8) -> Option<u8> {
        fn parse(c: char, radix: u8) -> Option<u8> {
            let d = (c as u8).checked_sub(b'0')?;
            if d < radix { Some(d) } else { None }
        }
        self.atomically(|p| p.char().and_then(|c| parse(c, radix)))
    }
    fn pair(&mut self, sep: char) -> Option<(u32, u32)> {
        self.atomically(|p| {
            let a = p.number(10, 50);
            let mid = if a.is_some() { p.given(sep) } else { None };
            let b = if mid.is_some() {
                p.number(10, 50)
            } else {
                None
            };
            match (a, b) {
                (Some(a), Some(b)) => Some((a, b)),
                _ => None,
            }
        })
    }
    fn number(&mut self, radix: u8, most: u32) -> Option<u32> {
        self.atomically(|p| {
            let mut n = 0;
            while let Some(d) = p.digit(radix) {
                n = n * radix as u32 + d as u32;
            }
            if n > most { None } else { Some(n) }
        })
    }
}

#[derive(PartialEq)]
enum Action {
    None,
    End(i32),
}

struct Input<'a> {
    left: &'a [u8],
}

fn read_byte(input: &mut Input, short: i32, f: impl FnOnce(u8) -> Action) -> Action {
    match input.left.split_first() {
        Some((&b, rest)) => {
            input.left = rest;
            f(b)
        }
        None => Action::End(short),
    }
}

fn sum(input: &mut Input, bits: &mut u64) -> Action {
    loop {
        let mut byte = 0;
        if let Action::End(e) = read_byte(input, -1, |b| {
            byte = b;
            Action::None
        }) {
            return Action::End(e);
        }
        *bits = *bits << 4 | byte as u64;
        if byte == 9 {
            return Action::None;
        }
    }
}

fn whole(s: &str, sep: char) -> Result<(u32, u32), String> {
    let mut p = Parser {
        s: s.as_bytes(),
        pos: 0,
    };
    match p.till_eof(|p| p.pair(sep)) {
        Some(pair) => Ok(pair),
        None => Err(format!("no pair in {s}, at {}", p.pos)),
    }
}

pub fn run() -> String {
    let mut p = Parser {
        s: b"12:777;abd",
        pos: 0,
    };
    let first = (
        p.number(10, 99),
        p.given(';'),
        p.given(':'),
        p.number(8, 500),
        p.number(8, 511),
    );
    let words = (p.given(';'), p.given('a'), p.given('c'), p.digit(10));
    let mut input = Input {
        left: &[1, 2, 9, 4],
    };
    let mut bits = 0;
    let ends = (
        sum(&mut input, &mut bits) == Action::None,
        sum(&mut input, &mut bits) == Action::End(-1),
    );
    let wholes = [whole("4:5", ':'), whole("4:5;", ':'), whole("4;51", ';')];
    format!(
        "{first:?} {wholes:?} {words:?} {} {ends:?} {bits:x} {}",
        p.pos,
        input.left.len()
    )
}
