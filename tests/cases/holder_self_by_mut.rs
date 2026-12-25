// A trait method that takes `self` on a `&mut T`, as serde's `Serializer` for `&mut Serializer<W>`:
// a call that knows its type writes the value itself, also from a copy of a generic function, and one
// that makes a holder hands it back.
struct Ser {
    out: Vec<u8>,
}

struct Count<W> {
    out: W,
}

struct Total {
    n: u32,
}

trait Push {
    fn push(&mut self, n: u8);
}

impl Push for Total {
    fn push(&mut self, n: u8) {
        self.n += n as u32
    }
}

trait Put {
    fn put(self, n: u8);
}

trait Start {
    type Part;
    fn start(self, bad: bool) -> Result<Self::Part, String>;
}

enum Part<'a> {
    Map { ser: &'a mut Ser },
}

impl<'a> Start for &'a mut Ser {
    type Part = Part<'a>;
    fn start(self, bad: bool) -> Result<Part<'a>, String> {
        if bad {
            return Err("refused".to_string());
        }
        self.out.push(b'{');
        Ok(Part::Map { ser: self })
    }
}

impl<'a> Put for &'a mut Ser {
    fn put(self, n: u8) {
        self.out.push(n)
    }
}

impl<'a, W: Push> Put for &'a mut Count<W> {
    fn put(self, n: u8) {
        self.out.push(n)
    }
}

impl Part<'_> {
    fn entry(&mut self, n: u8) {
        match self {
            Part::Map { ser } => ser.out.push(b'0' + n),
        }
    }
}

fn write<S: Put>(s: S) {
    s.put(b'!')
}

fn one(ser: &mut Ser, bad: bool) -> Result<(), String> {
    ser.put(b'<');
    let mut map = ser.start(bad)?;
    map.entry(1);
    map.entry(2);
    Ok(())
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    println!("{:?}", one(&mut ser, false));
    println!("{:?}", one(&mut ser, true));
    ser.put(b'>');
    write(&mut ser);
    write(&mut ser);
    println!("{}", String::from_utf8_lossy(&ser.out));
    let mut count = Count { out: Total { n: 0 } };
    count.put(1);
    write(&mut count);
    println!("{}", count.out.n);
}
