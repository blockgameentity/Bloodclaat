// An enum that keeps the `&mut` it is made from, answered in `Ok` by a method of the value kept, as
// serde_json's Compound: the value is the enum's while it lives, and comes back on every way out.
struct Ser {
    out: Vec<u8>,
    depth: u32,
}

enum Part<'a> {
    Map { ser: &'a mut Ser, first: bool },
    Seq { ser: &'a mut Ser },
}

impl Ser {
    fn start(&mut self, bad: bool) -> Result<Part<'_>, String> {
        if bad {
            return Err("refused".to_string());
        }
        self.out.push(b'{');
        Ok(Part::Map { ser: self, first: true })
    }
    fn list(&mut self) -> Option<Part<'_>> {
        self.out.push(b'[');
        Some(Part::Seq { ser: self })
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
                ser.depth += 1;
            }
            Part::Seq { ser } => {
                ser.out.push(b'0' + n);
            }
        }
    }
    fn written(&self) -> usize {
        match self {
            Part::Map { ser, .. } => ser.out.len(),
            Part::Seq { ser } => ser.out.len(),
        }
    }
}

fn check(n: u8) -> Result<(), String> {
    if n > 9 { Err("big".to_string()) } else { Ok(()) }
}

fn one(ser: &mut Ser, bad: bool, n: u8) -> Result<usize, String> {
    let mut map = ser.start(bad)?;
    map.entry(1);
    check(n)?;
    map.entry(n);
    Ok(map.written())
}

fn main() {
    let mut ser = Ser { out: Vec::new(), depth: 0 };
    println!("{:?}", one(&mut ser, false, 2));
    println!("{:?}", one(&mut ser, true, 3));
    println!("{:?}", one(&mut ser, false, 40));
    println!("{:?}", one(&mut ser, false, 4));
    for n in 0..3 {
        let mut list = ser.list().unwrap();
        list.entry(n);
        list.entry(n + 1);
    }
    println!("{} {}", String::from_utf8_lossy(&ser.out), ser.depth);
}
