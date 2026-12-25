// An enum that keeps the `&mut` it is made from, answered from either branch of an `if` and an early
// `return`, and handed on by another method, as serde_json's `serialize_map` and `serialize_struct`.
struct Ser {
    out: Vec<u8>,
}

enum Part<'a> {
    Map { ser: &'a mut Ser, first: bool },
}

impl Ser {
    fn map(&mut self, len: Option<usize>) -> Result<Part<'_>, String> {
        self.out.push(b'{');
        if len == Some(9) {
            return Err("nine".to_string());
        }
        if len == Some(1) {
            return Ok(Part::Map { ser: self, first: true });
        }
        if len == Some(0) {
            self.out.push(b'}');
            Ok(Part::Map { ser: self, first: false })
        } else {
            Ok(Part::Map { ser: self, first: true })
        }
    }
    fn record(&mut self, len: usize) -> Result<Part<'_>, String> {
        self.map(Some(len))
    }
}

impl Part<'_> {
    fn entry(&mut self, n: u8) {
        match self {
            Part::Map { ser, first } => {
                if !*first {
                    ser.out.push(b',');
                }
                *first = false;
                ser.out.push(b'0' + n);
            }
        }
    }
}

fn one(ser: &mut Ser, len: usize) -> Result<(), String> {
    let mut map = ser.record(len)?;
    map.entry(1);
    Ok(())
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    for len in [0, 1, 2, 9] {
        println!("{:?}", one(&mut ser, len));
    }
    println!("{}", String::from_utf8_lossy(&ser.out));
}
