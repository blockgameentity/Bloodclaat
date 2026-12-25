//@ gap: a struct that holds a `&mut` kept where it is not handed back
// The enum that keeps its `&mut` is also made where nothing would hand the value back.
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

fn put(part: &mut Part<'_>) {
    match part {
        Part::Map { ser } => ser.out.push(1),
    }
}

fn apart(ser: &mut Ser) {
    let mut kept = vec![Part::Map { ser }];
    put(&mut kept[0]);
}

fn main() {
    let mut ser = Ser { out: Vec::new() };
    if let Ok(mut part) = ser.start() {
        put(&mut part);
    }
    apart(&mut ser);
    println!("{}", ser.out.len());
}
