// The enum that keeps its `&mut` is consumed by a method of its own, as serde_json's `Compound` by
// `end`, of its own and of a trait: what it keeps comes back to the caller afterwards, also from a
// copy of a generic function.
struct Ser {
    out: Vec<u8>,
}

enum Part<'a> {
    Map { ser: &'a mut Ser },
    #[allow(dead_code)]
    Raw { ser: &'a mut Ser },
}

trait Start {
    type Part: End;
    fn start(self, bad: bool) -> Result<Self::Part, String>;
}

trait End {
    fn entry(&mut self, n: u8);
    fn end(self) -> Result<(), String>;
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

impl End for Part<'_> {
    fn entry(&mut self, n: u8) {
        match self {
            Part::Map { ser } => ser.out.push(b'0' + n),
            Part::Raw { .. } => unreachable!(),
        }
    }
    fn end(self) -> Result<(), String> {
        match self {
            Part::Map { ser } => ser.out.push(b'}'),
            Part::Raw { .. } => unreachable!(),
        }
        Ok(())
    }
}

impl Part<'_> {
    fn close(self) {
        match self {
            Part::Map { ser } => ser.out.push(b']'),
            Part::Raw { .. } => unreachable!(),
        }
    }
}

fn one(ser: &mut Ser, bad: bool) -> Result<(), String> {
    let mut map = ser.start(bad)?;
    map.entry(1);
    map.end()?;
    Ok(())
}

fn two(ser: &mut Ser, bad: bool) -> Result<(), String> {
    let other = ser.start(bad)?;
    other.close();
    Ok(())
}

fn all<S: Start>(s: S, n: u8) -> Result<(), String> {
    let mut part = s.start(false)?;
    part.entry(n);
    part.end()
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    println!("{:?}", one(&mut ser, false));
    println!("{:?}", one(&mut ser, true));
    println!("{:?}", two(&mut ser, false));
    println!("{:?}", two(&mut ser, true));
    println!("{:?}", all(&mut ser, 7));
    println!("{}", String::from_utf8_lossy(&ser.out));
}
