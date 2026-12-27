// `#[derive(Debug)]` over an `Option` of an enum that may hold a `&'static [u8]`, as aws-runtime's `SigningOptions`
// with its `payload_override: Option<SignableBody<'static>>`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
enum Body<'a> {
    Bytes(&'a [u8]),
    Unsigned,
    Precomputed(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Options {
    twice: bool,
    payload: Option<Body<'static>>,
}

impl Default for Options {
    fn default() -> Self {
        Options { twice: true, payload: None }
    }
}

fn main() {
    let mut o = Options::default();
    println!("{o:?}");
    for b in [Body::Bytes(b"ab"), Body::Unsigned, Body::Precomputed("x".to_string())] {
        o.payload = Some(b);
        println!("{o:?} {}", o == Options::default());
    }
    println!("{:?}", Body::Bytes(&[1, 2]));
}
