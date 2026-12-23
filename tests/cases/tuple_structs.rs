#[derive(Clone, Copy)]
pub struct Meters(u64);

#[derive(Clone, Copy)]
pub struct Pair(u64, i32);

pub struct Named(String, Meters);

pub enum Wrapped {
    One(Pair),
    None,
}

impl From<Meters> for Wrapped {
    fn from(m: Meters) -> Wrapped {
        Wrapped::One(Pair(m.0, -1))
    }
}

fn double(Meters(v): Meters) -> u64 {
    v * 2
}

fn kind(p: Pair) -> u64 {
    match p {
        Pair(0, _) => 1,
        Pair(_, -1) => 2,
        Pair(a, b) => a + b as u64,
    }
}

fn inside(w: &Wrapped) -> u64 {
    match w {
        Wrapped::One(Pair(a, _)) => *a,
        Wrapped::None => 9,
    }
}

pub fn run() -> String {
    let mut p = Pair(3, 4);
    p.0 += 10;
    let Pair(left, right) = p;
    let n = Named(String::from("x"), Meters(5));
    let Named(ref name, Meters(len)) = n;
    let w = Wrapped::from(Meters(7));
    format!(
        "{left} {right} {} {} {} {} {name}{len} {} {}",
        double(Meters(21)),
        kind(Pair(0, 5)),
        kind(Pair(5, -1)),
        kind(p),
        inside(&w),
        inside(&Wrapped::None),
    )
}
