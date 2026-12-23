use std::fmt::Write;
use std::hint::unreachable_unchecked;

fn pick(n: u32) -> &'static str {
    match n % 3 {
        0 => "a",
        1 => "b",
        2 => "c",
        _ => unsafe { unreachable_unchecked() },
    }
}

fn check(n: u32) -> u32 {
    if n > 100 {
        unsafe { unreachable_unchecked() }
    }
    let half = if n % 2 == 0 { n / 2 } else { unsafe { unreachable_unchecked() } };
    half
}

pub fn run() -> String {
    let mut out = String::new();
    for n in 0..4 {
        writeln!(out, "{} {}", pick(n), check(n * 2)).unwrap();
    }
    out
}
