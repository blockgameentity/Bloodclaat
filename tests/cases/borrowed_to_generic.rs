// A borrowed `str` given by value to a generic function that keeps it, as flag parsers do.
use std::fmt::Display;

struct Bad {
    got: String,
}

impl Bad {
    fn new(flag: impl Display) -> Bad {
        let _flag = flag;
        Bad { got: _flag.to_string() }
    }
}

fn parse(input: &str) -> Result<u32, Bad> {
    let mut bits = 0;
    for flag in input.split('|') {
        let flag = flag.trim();
        if flag.is_empty() {
            return Err(Bad::new("empty"));
        }
        bits |= match u32::from_str_radix(flag, 16) {
            Ok(v) => v,
            Err(_) => return Err(Bad::new(flag)),
        };
    }
    Ok(bits)
}

fn main() {
    println!("{} {} {}", parsed("7f"), parsed("0x1 | 0xzz"), parsed("0x1 | 2"));
    for f in ["f | 10", "1|zz", "1|"] {
        match parse(f) {
            Ok(v) => println!("{v} {f}"),
            Err(b) => println!("bad {} {f}", b.got),
        }
    }
}

// The same from a trait method, whose parameter is what is handed on.
trait ParseHex: Sized {
    fn parse_hex(input: &str) -> Result<Self, Bad>;
}

macro_rules! parse_hex {
    ($($t:ty),*) => {$(
        impl ParseHex for $t {
            fn parse_hex(input: &str) -> Result<Self, Bad> {
                <$t>::from_str_radix(input, 16).map_err(|_| Bad::new(input))
            }
        }
    )*};
}

parse_hex!(u8, i16);

fn shown<T: ParseHex + Display>(input: &str) -> String {
    match T::parse_hex(input) {
        Ok(a) => a.to_string(),
        Err(e) => format!("no {}", e.got),
    }
}

fn joined<T: ParseHex + Display>(input: &str) -> Result<String, Bad> {
    let mut out = String::new();
    for flag in input.split('|') {
        let flag = flag.trim();
        if flag.is_empty() {
            return Err(Bad::new("empty"));
        }
        let bits = if let Some(hex) = flag.strip_prefix("0x") {
            T::parse_hex(hex).map_err(|_| Bad::new(flag))?
        } else {
            return Err(Bad::new(flag));
        };
        out.push_str(&bits.to_string());
    }
    Ok(out)
}

fn parsed(input: &str) -> String {
    match joined::<u8>(input) {
        Ok(j) => println!("{j}"),
        Err(e) => println!("no {}", e.got),
    }
    let a = shown::<u8>(input);
    let b = shown::<i16>(input);
    format!("{a} {b}")
}
