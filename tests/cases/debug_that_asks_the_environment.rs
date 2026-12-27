// `#[derive(Debug)]` over an `Option` of an enum whose own `Debug`, written by hand, reads an environment variable, as
// aws-runtime's `SigningOptions` with its `payload_override: Option<SignableBody<'static>>`.
use std::fmt;

#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
enum Body<'a> {
    Bytes(&'a [u8]),
    Unsigned,
    Precomputed(String),
}

impl fmt::Debug for Body<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let show = std::env::var("BC_SHOW_BODY_IN_A_CASE").map(|v| v.eq_ignore_ascii_case("true")).unwrap_or_default();
        match self {
            Self::Bytes(b) => {
                if show {
                    f.debug_tuple("Bytes").field(b).finish()
                } else {
                    let redacted = format!("** {} bytes **", b.len());
                    f.debug_tuple("Bytes").field(&redacted).finish()
                }
            }
            Self::Unsigned => write!(f, "Unsigned"),
            Self::Precomputed(s) => f.debug_tuple("Precomputed").field(s).finish(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Options {
    twice: bool,
    payload: Option<Body<'static>>,
}

#[derive(Debug, Default)]
struct Config {
    options: Vec<Options>,
}

fn main() {
    let mut o = Options { twice: true, payload: None };
    println!("{o:?}");
    let mut c = Config::default();
    for b in [Body::Bytes(b"ab"), Body::Unsigned, Body::Precomputed("x".to_string())] {
        o.payload = Some(b);
        println!("{o:?}");
        c.options.push(o.clone());
    }
    println!("{c:#?}");
}
