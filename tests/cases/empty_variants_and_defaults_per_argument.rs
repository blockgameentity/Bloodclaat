use std::marker::PhantomData;

#[derive(Debug)]
enum Fault {
    Length(),
    Twice {},
    Other(u32),
}

struct Zone<T> {
    at: u32,
    of: PhantomData<T>,
}

struct Here;
struct There;

impl Default for Zone<Here> {
    fn default() -> Self {
        Zone { at: 1, of: PhantomData }
    }
}

impl Default for Zone<There> {
    fn default() -> Self {
        Zone { at: 2, of: PhantomData }
    }
}

fn name(f: &Fault) -> u32 {
    match f {
        Fault::Length() => 0,
        Fault::Twice {} => 1,
        Fault::Other(n) => *n,
    }
}

fn main() {
    let all = [Fault::Length(), Fault::Twice {}, Fault::Other(9)];
    for f in &all {
        println!("{f:?} {}", name(f));
    }
    let a: Zone<Here> = Default::default();
    let b: Zone<There> = Default::default();
    println!("{} {}", a.at, b.at);
}
