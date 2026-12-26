//! A trait's method takes by value an enum that keeps a slice, and is called with the type before
//! it or on a value: what is given is a parameter, a local or made on the way, as protobuf's
//! `get_from_unknown` and `ReflectMap::get`.
#[derive(Debug, PartialEq)]
pub enum Wire<'o> {
    Fixed(u32),
    Varint(u64),
    Bytes(&'o [u8]),
}

pub trait Kind {
    type Value;
    fn read(wire: Wire) -> Option<Self::Value>;
    fn name() -> &'static str;
}

pub struct Uint;
pub struct Sint;
pub struct Text;

impl Kind for Uint {
    type Value = u32;
    fn read(wire: Wire) -> Option<u32> {
        match wire {
            Wire::Varint(v) => Some(v as u32),
            Wire::Fixed(v) => Some(v),
            _ => None,
        }
    }
    fn name() -> &'static str {
        "uint"
    }
}

impl Kind for Sint {
    type Value = i32;
    fn read(wire: Wire) -> Option<i32> {
        Uint::read(wire).map(|n| ((n >> 1) as i32) ^ -((n & 1) as i32))
    }
    fn name() -> &'static str {
        "sint"
    }
}

impl Kind for Text {
    type Value = String;
    fn read(wire: Wire) -> Option<String> {
        match wire {
            Wire::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        }
    }
    fn name() -> &'static str {
        "text"
    }
}

pub trait Runtime {
    fn take(&self, wire: Wire, strict: bool) -> Option<i64>;
}

pub struct Whole(i64);

impl Runtime for Whole {
    fn take(&self, wire: Wire, strict: bool) -> Option<i64> {
        if strict && wire == Wire::Fixed(0) {
            return None;
        }
        Sint::read(wire).map(|n| n as i64 + self.0)
    }
}

pub enum Of {
    Kept(Whole),
    Empty,
}

impl Of {
    fn take(&self, wire: Wire) -> Option<i64> {
        match self {
            Of::Kept(w) => w.take(wire, true),
            Of::Empty => None,
        }
    }
}

fn read<K: Kind>(wire: Wire) -> Option<K::Value> {
    K::read(wire)
}

fn main() {
    let bytes = vec![104u8, 105];
    let wire = Wire::Varint(7);
    println!("{:?} {:?}", Sint::read(wire), Uint::read(Wire::Fixed(9)));
    println!("{:?} {:?}", Text::read(Wire::Bytes(&bytes)), Text::read(Wire::Bytes(&bytes[1..])));
    println!("{:?} {:?} {}", read::<Text>(Wire::Bytes(&bytes)), read::<Sint>(Wire::Varint(4)), Text::name());
    let of = [Of::Kept(Whole(100)), Of::Empty];
    for o in &of {
        println!("{:?} {:?} {:?}", o.take(Wire::Varint(9)), o.take(Wire::Fixed(0)), o.take(Wire::Bytes(&bytes)));
    }
    println!("{} {}", Uint::name(), Sint::name());
}
