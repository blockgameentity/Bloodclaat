//! What a trait asks of an associated type holds for the parameter that stands for it.
trait Symbol: Copy {
    fn value(&self) -> u32;
}

trait Sized32 {
    fn size(&self) -> u32;
}

trait Header {
    type Symbol: Symbol + Sized32;
}

#[derive(Clone, Copy)]
struct Short(u16);

impl Symbol for Short {
    fn value(&self) -> u32 {
        self.0 as u32
    }
}

impl Sized32 for Short {
    fn size(&self) -> u32 {
        2
    }
}

struct Pe;

impl Header for Pe {
    type Symbol = Short;
}

fn read<H: Header>(s: &H::Symbol) -> u32 {
    let own = *s;
    own.value() + s.size()
}

fn main() {
    let s = Short(40);
    println!("{}", read::<Pe>(&s));
}
