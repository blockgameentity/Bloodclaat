//! `chars()` of a part of the text that a struct borrows, answered by a method; and the second half of `split_at_mut`
//! given to a function beside a list made there.
#[derive(Clone, Copy)]
struct Span<'a> {
    text: &'a str,
}

impl<'a> Span<'a> {
    fn as_str(&self) -> &'a str {
        self.text
    }
}

struct Stream<'a> {
    pos: usize,
    end: usize,
    span: Span<'a>,
}

impl<'a> Stream<'a> {
    fn chars(&self) -> std::str::Chars<'a> {
        self.span.as_str()[self.pos..self.end].chars()
    }
    fn skip(&mut self, f: fn(char) -> bool) -> usize {
        let mut n = 0;
        for c in self.chars() {
            if !f(c) {
                break;
            }
            n += 1;
            self.pos += c.len_utf8();
        }
        n
    }
}

fn add(a: &mut [u64], b: &[u64]) -> u64 {
    let mut carry = 0;
    for (i, x) in a.iter_mut().enumerate() {
        let sum = *x as u128 + b.get(i).copied().unwrap_or(0) as u128 + carry as u128;
        *x = sum as u64;
        carry = (sum >> 64) as u64;
    }
    carry
}

fn mac(acc: &mut [u64], b: &[u64], c: u64) -> u64 {
    let mut carry = 0u128;
    let (lo, hi) = acc.split_at_mut(b.len());
    for (a, &b) in lo.iter_mut().zip(b) {
        carry += *a as u128 + b as u128 * c as u128;
        *a = carry as u64;
        carry >>= 64;
    }
    add(hi, &[carry as u64])
}

pub fn run() -> String {
    let mut s = Stream {
        pos: 1,
        end: 7,
        span: Span { text: "xabcé1y" },
    };
    let n = s.skip(|c| c.is_alphabetic());
    let mut acc = [1, 2, u64::MAX, 0];
    let last = mac(&mut acc, &[u64::MAX, 5], 7);
    let mut full = [0, u64::MAX];
    let over = mac(&mut full, &[u64::MAX], 2);
    format!(
        "{n} {} {:?} {acc:?} {last} {full:?} {over}",
        s.pos,
        s.chars().next()
    )
}
