//! A parameter bounded by `Into` of a number that a parameter's type names: the function is generic.
#[derive(Clone, Copy)]
enum Choice {
    Left,
    Right,
}

impl From<Choice> for u32 {
    fn from(c: Choice) -> u32 {
        match c {
            Choice::Left => 1,
            Choice::Right => 2,
        }
    }
}

enum Wrapped<T> {
    Value(T),
    Unknown(u32),
}

impl<T: Into<u32>> From<Wrapped<T>> for u32 {
    fn from(w: Wrapped<T>) -> u32 {
        match w {
            Wrapped::Unknown(u) => u,
            Wrapped::Value(t) => t.into(),
        }
    }
}

fn main() {
    let a = u32::from(Wrapped::Value(Choice::Right));
    let b: u32 = Wrapped::<Choice>::Unknown(7).into();
    let c = u32::from(Wrapped::Value(Choice::Left));
    println!("{a} {b} {c}");
}
