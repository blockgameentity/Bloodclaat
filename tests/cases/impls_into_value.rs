//! A parameter bounded by `Into<u32>` or `Into<String>`: callers give what converts to it.
#[derive(Clone, Copy)]
struct Code(u8);

impl From<Code> for u32 {
    fn from(c: Code) -> u32 {
        u32::from(c.0) + 1000
    }
}

fn wide(a: impl Into<u32>) -> u32 {
    let v: u32 = a.into();
    v + 1
}

fn greet<S: Into<String>>(name: S) -> String {
    let mut s: String = name.into();
    s.push('!');
    s
}

fn main() {
    println!("{} {} {} {}", wide(7u8), wide(8u16), wide(9u32), wide(Code(2)));
    let owned = String::from("own");
    println!("{} {}", greet("lent"), greet(owned));
}
