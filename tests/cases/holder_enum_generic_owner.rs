// The value kept is over a type parameter, as serde_json's `Serializer<W, F>`: the method that makes the
// enum is copied for each, which knows the empty one left in its place.
struct Ser<W> {
    out: W,
}

enum Part<'a, W> {
    Map { ser: &'a mut Ser<W> },
}

impl<W> Ser<W> {
    fn map(&mut self) -> Result<Part<'_, W>, String> {
        Ok(Part::Map { ser: self })
    }
}

impl Part<'_, Vec<u8>> {
    fn put(&mut self, n: u8) {
        match self {
            Part::Map { ser } => ser.out.push(n),
        }
    }
}

fn one(ser: &mut Ser<Vec<u8>>) -> Result<(), String> {
    let mut part = ser.map()?;
    part.put(7);
    Ok(())
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    let _ = one(&mut ser);
    println!("{:?}", ser.out);
}
