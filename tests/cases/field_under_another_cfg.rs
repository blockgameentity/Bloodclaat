//@ gap: listed otherwise than
struct Other {
    #[cfg(not(debug_assertions))]
    first: u32,
    a: u32,
    b: u32,
}

fn sum(o: &Other) -> u32 {
    o.a + o.b
}

fn build() -> u32 {
    let o = Other { first: 7, a: 1, b: 2 };
    sum(&o) + o.first
}

fn main() {
    println!("{}", build());
}
