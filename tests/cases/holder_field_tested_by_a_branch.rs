// A struct that holds a `&mut Formatter` is last used where a branch tests one of its fields, and the
// owner is written to inside of that branch, as serde's `invalid type: floating point` message does.
use std::fmt::{self, Display, Write};

struct WithDecimalPoint(f64);

impl Display for WithDecimalPoint {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        struct LookForDecimalPoint<'f, 'a> {
            formatter: &'f mut fmt::Formatter<'a>,
            has_decimal_point: bool,
        }

        impl<'f, 'a> fmt::Write for LookForDecimalPoint<'f, 'a> {
            fn write_str(&mut self, fragment: &str) -> fmt::Result {
                self.has_decimal_point |= fragment.contains('.');
                self.formatter.write_str(fragment)
            }

            fn write_char(&mut self, ch: char) -> fmt::Result {
                self.has_decimal_point |= ch == '.';
                self.formatter.write_char(ch)
            }
        }

        if self.0.is_finite() {
            let mut writer = LookForDecimalPoint { formatter, has_decimal_point: false };
            write!(writer, "{}", self.0)?;
            if !writer.has_decimal_point {
                formatter.write_str(".0")?;
            }
        } else {
            write!(formatter, "{}", self.0)?;
        }
        Ok(())
    }
}

struct Counter<'a> {
    list: &'a mut Vec<u32>,
    full: bool,
}

impl<'a> Counter<'a> {
    fn add(&mut self, n: u32) -> bool {
        self.list.push(n);
        self.full = self.list.len() > 2;
        self.full
    }
}

fn both_ways(list: &mut Vec<u32>, n: u32) -> usize {
    let mut counter = Counter { list, full: false };
    counter.add(n);
    if counter.full {
        list.clear();
    } else {
        list.push(100);
    }
    list.len()
}

// The last use runs only when `on` holds; the owner has what was written either way.
fn maybe(list: &mut Vec<u32>, on: bool) -> usize {
    let mut counter = Counter { list, full: false };
    counter.add(7);
    if on && counter.add(8) {
        list.push(1);
    } else {
        list.push(2);
    }
    list.len()
}

fn main() {
    for x in [1.0, 1.5, -3.0, 1e21, f64::NAN, f64::INFINITY] {
        println!("[{}]", WithDecimalPoint(x));
    }
    let mut list = Vec::new();
    println!("{} {:?}", both_ways(&mut list, 1), list);
    println!("{} {:?}", both_ways(&mut list, 2), list);
    println!("{} {:?}", maybe(&mut list, false), list);
    println!("{} {:?}", maybe(&mut list, true), list);
}
