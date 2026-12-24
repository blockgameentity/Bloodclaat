#[derive(Debug, PartialEq, Eq)]
struct Bases {
    at: u64,
}

#[derive(Debug, PartialEq, Eq)]
struct Entry<'a, R> {
    bases: &'a Bases,
    rest: R,
}

fn main() {
    let b = Bases { at: 3 };
    let e = Entry { bases: &b, rest: 1u32 };
    let f = Entry { bases: &b, rest: 1u32 };
    println!("{:?} {}", e, e == f);
}
