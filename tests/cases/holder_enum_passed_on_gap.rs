//@ gap: a struct that holds a `&mut` and is passed on
// The enum that keeps its `&mut` is consumed by its own method: not handled yet, and never a copy.
struct Ser {
    out: Vec<u8>,
}

enum Part<'a> {
    Map { ser: &'a mut Ser },
}

impl Ser {
    fn start(&mut self) -> Result<Part<'_>, String> {
        Ok(Part::Map { ser: self })
    }
}

impl Part<'_> {
    fn end(self) {
        match self {
            Part::Map { ser } => ser.out.push(1),
        }
    }
}

fn one(ser: &mut Ser) -> Result<(), String> {
    let map = ser.start()?;
    map.end();
    Ok(())
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    let _ = one(&mut ser);
    println!("{}", ser.out.len());
}
