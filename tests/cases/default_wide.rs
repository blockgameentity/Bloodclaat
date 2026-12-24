#[derive(Default)]
struct Bits {
    v: u128,
    w: i128,
    at: u32,
}

fn main() {
    let mut b = Bits::default();
    b.v |= 1 << 100;
    b.w -= 1;
    println!("{} {} {}", b.v, b.w, b.at);
}
