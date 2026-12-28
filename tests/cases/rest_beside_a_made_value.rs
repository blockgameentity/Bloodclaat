//! What is left of the input beside what was read of it.
struct Item<'a, T>(&'a [u8], T);
impl<'a, T> Item<'a, T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> Item<'a, U> {
        Item(self.0, f(self.1))
    }
    fn consume_value(self, f: impl FnOnce(T) -> Option<()>) -> Option<&'a [u8]> {
        f(self.1)?;
        Some(self.0)
    }
}
#[derive(Clone, Copy)]
enum Sign {
    Minus,
    Plus,
}
#[derive(Default)]
struct Parsed {
    day: Option<u8>,
    month: Option<i8>,
}
#[derive(Clone, Copy)]
struct Pad(u8);
enum Part<'a> {
    Day(Pad),
    Month(Pad),
    Text(&'a [u8]),
}
fn sign(input: &[u8]) -> Option<Item<'_, Sign>> {
    match input {
        [b'-', rest @ ..] => Some(Item(rest, Sign::Minus)),
        [b'+', rest @ ..] => Some(Item(rest, Sign::Plus)),
        _ => None,
    }
}
struct Digits<const N: u8>;
impl<const N: u8> Digits<N> {
    fn parse(input: &[u8]) -> Option<Item<'_, u32>> {
        if input.len() < N as usize {
            return None;
        }
        let mut v = 0;
        for b in &input[..N as usize] {
            v = v * 10 + (b - b'0') as u32;
        }
        Some(Item(&input[N as usize..], v))
    }
}
fn year(input: &[u8]) -> Option<Item<'_, i32>> {
    Some(match sign(input) {
        Some(Item(input, sign)) => Digits::<6>::parse(input)?.map(|val| {
            let val = val.cast_signed();
            match sign {
                Sign::Minus => -val,
                Sign::Plus => val,
            }
        }),
        None => Digits::<4>::parse(input)?.map(|val| val as i32),
    })
}
fn day(input: &[u8], pad: Pad) -> Option<Item<'_, u8>> {
    Digits::<2>::parse(input).map(|i| i.map(|v| v as u8 + pad.0))
}
impl Parsed {
    fn set_day(&mut self, v: u8) -> Option<()> {
        if v > 31 {
            return None;
        }
        self.day = Some(v);
        Some(())
    }
    fn set_month(&mut self, v: i8) -> Option<()> {
        self.month = Some(v);
        Some(())
    }
    fn parse<'a>(&mut self, input: &'a [u8], part: &Part<'_>) -> Result<&'a [u8], &'static str> {
        match part {
            Part::Day(p) => day(input, *p)
                .and_then(|i| i.consume_value(|v| self.set_day(v)))
                .ok_or("day"),
            Part::Month(p) => day(input, *p)
                .and_then(|i| i.map(|v| v as i8).consume_value(|v| self.set_month(v)))
                .ok_or("month"),
            Part::Text(t) => input.strip_prefix(*t).ok_or("text"),
        }
    }
}
pub fn run() -> String {
    let y: Vec<_> = [&b"2024-"[..], b"-001999x", b"+12"]
        .iter()
        .map(|i| year(i).map(|Item(r, v)| (r.len(), v)))
        .collect();
    let mut p = Parsed::default();
    let r = p
        .parse(b"12/07!", &Part::Day(Pad(0)))
        .map(|rest| rest.len());
    let s = p.parse(b"/07", &Part::Text(b"/")).map(|rest| rest.len());
    let t = p.parse(b"07!", &Part::Month(Pad(1))).map(|rest| rest.len());
    let bad = Parsed::default().parse(b"77/07", &Part::Day(Pad(0)));
    format!("{y:?} {r:?} {s:?} {t:?} {bad:?} {:?} {:?}", p.day, p.month)
}
