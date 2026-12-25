// A struct that holds a `&mut` made from what a held enum keeps, given by value to a generic method
// that consumes it with a method of its own, as serde_json's `serialize_key` with `MapKeySerializer`.
struct Ser { out: Vec<u8>, n: u32 }
struct KeySer<'a> { ser: &'a mut Ser }
trait Sink { fn word(self) -> Result<(), String>; }
impl<'a> Sink for KeySer<'a> { fn word(self) -> Result<(), String> { self.ser.out.push(b'k'); Ok(()) } }
struct K(u8);
trait Say { fn say<S: Sink>(&self, s: S) -> Result<(), String>; }
impl Say for K { fn say<S: Sink>(&self, s: S) -> Result<(), String> { s.word() } }
enum Part<'a> { Map { ser: &'a mut Ser, first: bool } }
impl Ser { fn map(&mut self) -> Result<Part<'_>, String> { Ok(Part::Map { ser: self, first: true }) } }
impl Part<'_> {
    fn entry(&mut self) -> Result<(), String> {
        match self {
            Part::Map { ser, first } => {
                if !*first { ser.out.push(b','); }
                *first = false;
                let k = K(1);
                k.say(KeySer { ser: *ser })?;
                ser.n += 1;
                Ok(())
            }
        }
    }
}
fn one(ser: &mut Ser) -> Result<(), String> {
    let mut m = ser.map()?;
    m.entry()?;
    m.entry()?;
    Ok(())
}
fn main() {
    let mut ser = Ser { out: Vec::new(), n: 0 };
    println!("{:?}", one(&mut ser));
    println!("{:?} {}", ser.out, ser.n);
}
