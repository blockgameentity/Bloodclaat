// Where a `#[track_caller]` function that answers a `Location` was called: written out, through
// macros as `log` writes them, and kept in a struct.

use std::fmt::Arguments;
use std::panic::Location;

#[track_caller]
fn loc() -> &'static Location<'static> {
    Location::caller()
}

struct Record {
    at: &'static Location<'static>,
    text: String,
}

fn take(a: Arguments, level: u8, at: &'static Location<'static>) {
    let r = Record { at, text: format!("{a} {level}") };
    println!("{} {}:{}:{}", r.text, r.at.file(), r.at.line(), r.at.column());
}

fn here() -> (u32, u32) {
    let l = Location::caller();
    (l.line(), l.column())
}

mod log {
    macro_rules! log {
        ($lvl:expr, $($arg:tt)+) => ({
            let lvl = $lvl;
            if lvl <= 3 {
                crate::take(format_args!($($arg)+), lvl, crate::loc());
            }
        });
    }
    macro_rules! error {
        ($($arg:tt)+) => ($crate::log::log!(1, $($arg)+))
    }
    macro_rules! info {
        ($($arg:tt)+) => ($crate::log::log!(2, $($arg)+))
    }
    pub(crate) use {error, info, log};
}

fn main() {
    let a = loc();
    println!("{}:{}", a.line(), a.column());
    println!("{:?}", here());
    log::info!("just a literal");
    // A quote in a comment, "log::info!(, and in a string: neither opens anything.
    let decoy = "info!( /* \" ";
    let quote = ('"', r#"a!(""#, b'(');
    println!("{decoy}{:?}", quote); log::info!("after a string {}", 5 + 1);
    log::error!(
        "over {} lines {}",
        2,
        "of arguments"
    );
    /* nested /* comment with log::info!( */ */
    if a.line() > 0 {
        for i in 0..2u8 {
            log::info!("in a loop {i}");
        }
    }
    crate::log::error!("{}", "with its path written out");
    let shown = || log::info!("in a closure");
    shown();
}
