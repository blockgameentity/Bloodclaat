// Why a number could not be read, asked of the error, matched, compared and printed; and what a program
// promises of its values with `assert_unchecked` and `unwrap_unchecked`.
use std::num::IntErrorKind;

#[derive(Debug, Clone, PartialEq)]
enum Failure {
    Number(IntErrorKind),
    Other,
}

fn why(text: &str) -> &'static str {
    match text.parse::<i8>() {
        Ok(_) => "fine",
        Err(e) => match e.kind() {
            IntErrorKind::Empty => "empty",
            IntErrorKind::InvalidDigit => "digit",
            IntErrorKind::PosOverflow => "above",
            IntErrorKind::NegOverflow => "below",
            _ => "else",
        },
    }
}

fn all(kind: &IntErrorKind) -> &'static str {
    match kind {
        IntErrorKind::Empty => "E",
        IntErrorKind::InvalidDigit => "I",
        IntErrorKind::PosOverflow => "P",
        IntErrorKind::NegOverflow => "N",
        IntErrorKind::Zero => "Z",
        _ => "?",
    }
}

fn failure(text: &str) -> Failure {
    match text.parse::<u16>() {
        Err(e) if *e.kind() == IntErrorKind::Empty => Failure::Other,
        Err(e) => Failure::Number(e.kind().clone()),
        Ok(_) => Failure::Other,
    }
}

fn clamp(value: Option<u8>, high: u8) -> u8 {
    let n = unsafe { value.unwrap_unchecked() };
    unsafe { std::hint::assert_unchecked(n <= high) };
    n + 1
}

fn main() {
    for text in ["", "12", "x1", "200", "-200", "-"] {
        println!("{text:?} {} {:?}", why(text), failure(text));
    }
    if let Err(e) = "300".parse::<u8>() {
        println!("{:?} {}", e.kind(), all(e.kind()));
    }
    println!("{}", "0".parse::<std::num::NonZeroU8>().map_err(|e| all(e.kind())).unwrap_err());
    println!("{}", clamp(Some(4), 9));
    let word = Some(String::from("held"));
    println!("{}", unsafe { word.unwrap_unchecked() });
}
