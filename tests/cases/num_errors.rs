//! The errors of fallible numeric conversions, printed and compared.
use std::char::CharTryFromError;
use std::num::TryFromIntError;

fn narrow(x: i64) -> Result<u8, TryFromIntError> {
    let v = u8::try_from(x)?;
    Ok(v)
}

fn letter(x: u32) -> Result<char, CharTryFromError> {
    char::try_from(x)
}

pub fn run() -> String {
    let mut out = String::new();
    for x in [0i64, 255, 256, -1] {
        match narrow(x) {
            Ok(v) => out.push_str(&format!("{v} {};", u16::try_from(x).unwrap())),
            Err(e) => out.push_str(&format!("{e} {e:?};")),
        }
    }
    for x in [65u32, 0xd800] {
        match letter(x) {
            Ok(v) => out.push_str(&format!("{};", v as u32)),
            Err(e) => out.push_str(&format!("{e} {e:?} {};", e.to_string().len())),
        }
    }
    out.push_str(&format!("{:?} {:?}\n", narrow(7), narrow(700)));
    out.push_str(&zero());
    out
}
/// `NonZero`'s own failure, which names zero.
pub fn zero() -> String {
    let e = std::num::NonZeroU32::try_from(0u32).unwrap_err();
    format!("{e} {e:?} {}", e == narrow(-1).unwrap_err())
}
