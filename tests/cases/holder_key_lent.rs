// `serialize_key` of serde_json's `Compound`: an arm of `match self` lends the writer the enum keeps to a
// struct made for one call of a method of the key, then uses it again.
struct Ser<W> {
    out: W,
}

enum Part<'a, W> {
    Map { ser: &'a mut Ser<W>, first: bool },
}

struct Key<'a, W> {
    ser: &'a mut Ser<W>,
}

trait Emit {
    fn emit(self, n: u8) -> Result<(), String>;
}

trait Sink {
    fn sink(&mut self, n: u8);
}

impl Sink for Vec<u8> {
    fn sink(&mut self, n: u8) {
        self.push(n)
    }
}

impl<'a, W: Sink> Emit for Key<'a, W> {
    fn emit(self, n: u8) -> Result<(), String> {
        self.ser.out.sink(n);
        Ok(())
    }
}

trait Put {
    fn put<E: Emit>(&self, e: E) -> Result<(), String>;
}

impl Put for str {
    fn put<E: Emit>(&self, e: E) -> Result<(), String> {
        e.emit(self.as_bytes()[0])
    }
}

impl<W: Sink> Ser<W> {
    fn map(&mut self) -> Result<Part<'_, W>, String> {
        Ok(Part::Map { ser: self, first: true })
    }
}

impl<W: Sink> Part<'_, W> {
    fn key<T: ?Sized + Put>(&mut self, key: &T) -> Result<(), String> {
        match self {
            Part::Map { ser, first } => {
                if !*first {
                    ser.out.sink(b',');
                }
                *first = false;
                key.put(Key { ser: *ser })?;
                ser.out.sink(b':');
                Ok(())
            }
        }
    }
}

fn one(ser: &mut Ser<Vec<u8>>) -> Result<(), String> {
    let mut part = ser.map()?;
    part.key("a")?;
    for _ in 0..10000 {
        part.key("b")?;
    }
    Ok(())
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    println!("{:?}", one(&mut ser));
    println!("{}", ser.out.len());
    println!("{}", String::from_utf8_lossy(&ser.out[..12]));
}
