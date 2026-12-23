//! A program: reads its input, writes both streams and leaves with a failure from `main`.
use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let mut first = String::new();
    if io::stdin().read_line(&mut first).is_ok() {
        print!("first: {}", first);
    }
    let mut rest = String::new();
    if io::stdin().read_to_string(&mut rest).is_ok() {
        println!("rest: {}", rest.len());
    }
    let raw: i32 = 3;
    std::thread::sleep(Duration::from_millis(1));
    let mut err = io::stderr();
    let _ = writeln!(err, "status {}", raw);
    ExitCode::from(raw as u8)
}
