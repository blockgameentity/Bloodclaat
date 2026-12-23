trait Name {
    fn name() -> u32;
}

struct One;
struct Two;

impl Name for One {
    fn name() -> u32 {
        1
    }
}

impl Name for Two {
    fn name() -> u32 {
        2
    }
}

struct Wrap<T>(T);

impl<T: Name> Name for Wrap<T> {
    fn name() -> u32 {
        T::name() + 100
    }
}

fn ask<V: Name, R>(extra: R) -> (u32, R) {
    (V::name(), extra)
}

fn outer<R: Name>() -> String {
    let (a, b) = ask::<Wrap<R>, u32>(7);
    format!("{a} {b}")
}

pub fn run() -> String {
    format!("{} {}", outer::<One>(), outer::<Two>())
}
