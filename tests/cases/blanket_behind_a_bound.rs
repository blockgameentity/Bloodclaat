//! A blanket for types with arguments that only a bound asks for: `Encode` of what an `Option` or a list
//! holds, of a function's parameter, and a blanket over another blanket, as in der.
trait FixedTag { const TAG: u8; }
trait Tagged { fn tag(&self) -> u8; }
impl<T: FixedTag> Tagged for T { fn tag(&self) -> u8 { T::TAG } }

trait EncodeValue { fn value(&self) -> Vec<u8>; }

trait Encode { fn encode(&self) -> Vec<u8>; }

impl<T: EncodeValue + Tagged> Encode for T {
    fn encode(&self) -> Vec<u8> {
        let value = self.value();
        let mut out = vec![self.tag(), value.len() as u8];
        out.extend(value);
        out
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self) -> Vec<u8> {
        match self { Some(v) => v.encode(), None => Vec::new() }
    }
}

struct Integer(u8);
impl FixedTag for Integer { const TAG: u8 = 2; }
impl EncodeValue for Integer { fn value(&self) -> Vec<u8> { vec![self.0] } }

struct Specific<T> { number: u8, value: T }
impl<T> Tagged for Specific<T> { fn tag(&self) -> u8 { 0xA0 + self.number } }
impl<T: Encode> EncodeValue for Specific<T> { fn value(&self) -> Vec<u8> { self.value.encode() } }

impl<T> FixedTag for Vec<T> { const TAG: u8 = 0x30; }
impl<T: Encode> EncodeValue for Vec<T> {
    fn value(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for v in self { out.extend(v.encode()); }
        out
    }
}

fn length<T: Encode>(of: &T) -> usize { of.encode().len() }

struct Message { version: Option<Specific<Integer>>, names: Option<Vec<Integer>>, all: Vec<Vec<Integer>> }

pub fn run() -> String {
    let full = Message {
        version: Some(Specific { number: 1, value: Integer(3) }),
        names: Some(vec![Integer(4), Integer(5)]),
        all: vec![vec![Integer(6)], vec![]],
    };
    let bare = Message { version: None, names: None, all: vec![] };
    let mut out = String::new();
    for m in [&full, &bare] {
        out += &format!("{:?} {:?} {:?} {};", m.version.encode(), m.names.encode(), m.all.encode(), length(&m.all));
    }
    out + &length(&Specific { number: 2, value: vec![Integer(9)] }).to_string()
}
