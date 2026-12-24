//! A constructor that keeps a reference to a value of a type parameter in a field, as an encoder
//! keeps its engine.
trait Engine {
    fn encode(&self, byte: u8) -> u8;
}

struct Shift(u8);

impl Engine for Shift {
    fn encode(&self, byte: u8) -> u8 {
        byte + self.0
    }
}

struct Encoder<'e, E: Engine> {
    engine: &'e E,
    done: u32,
}

impl<'e, E: Engine> Encoder<'e, E> {
    fn new(engine: &'e E) -> Encoder<'e, E> {
        Encoder { engine, done: 0 }
    }

    fn push(&mut self, byte: u8) -> u8 {
        self.done += 1;
        self.engine.encode(byte)
    }
}

fn main() {
    let shift = Shift(3);
    let mut enc = Encoder::new(&shift);
    let a = enc.push(1);
    let b = enc.push(2);
    println!("{a} {b} {}", enc.done);
}
