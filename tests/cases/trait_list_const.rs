use std::fmt::Display;

trait Flags: Sized {
    const NAMES: &'static [&'static str];
    fn first() -> &'static str {
        Self::NAMES[0]
    }
}

struct Two;

impl Flags for Two {
    const NAMES: &'static [&'static str] = &["a", "b"];
}

fn count<F: Flags>() -> usize {
    F::NAMES.len()
}

const LEFT: u32 = 3;
const SAME: u32 = 3;

#[allow(unreachable_patterns)]
fn name(x: u32) -> &'static str {
    match x {
        1 => "one",
        LEFT => "left",
        SAME => "same",
        _ => "other",
    }
}

#[derive(Debug)]
struct Bad(String);

fn bad(flag: impl Display) -> Bad {
    Bad(flag.to_string())
}

fn parse(input: &str) -> Result<u32, Bad> {
    input.parse::<u32>().map_err(|_| bad(input))
}

pub fn run() -> String {
    format!("{} {} {} {} {:?} {:?}", count::<Two>(), Two::first(), name(3), name(9), parse("7"), parse("x"))
}
