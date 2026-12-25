//! `itoa` and `zmij`, mapped: a number written as they write it.

const RANDOM: u32 = 3000;

fn double(x: f64) {
    let mut a = zmij::Buffer::new();
    let mut b = zmij::Buffer::new();
    if x.is_finite() {
        println!("{:016x} {} {}", x.to_bits(), a.format(x), b.format_finite(x));
    } else {
        println!("{:016x} {}", x.to_bits(), a.format(x));
    }
}

fn single(x: f32) {
    let mut a = zmij::Buffer::new();
    let mut b = zmij::Buffer::new();
    if x.is_finite() {
        println!("{:08x} {} {}", x.to_bits(), a.format(x), b.format_finite(x));
    } else {
        println!("{:08x} {}", x.to_bits(), a.format(x));
    }
}

// The float, and the ones beside it.
fn near(x: f64) {
    let bits = x.to_bits();
    double(x);
    double(f64::from_bits(bits.wrapping_sub(1)));
    double(f64::from_bits(bits.wrapping_add(1)));
    let y = x as f32;
    let bits = y.to_bits();
    single(y);
    single(f32::from_bits(bits.wrapping_sub(1)));
    single(f32::from_bits(bits.wrapping_add(1)));
}

fn integers() {
    let mut b = itoa::Buffer::new();
    println!("{}", b.format(u8::MAX));
    println!("{}", b.format(0u8));
    println!("{}", b.format(i8::MIN));
    println!("{}", b.format(u16::MAX));
    println!("{}", b.format(i16::MIN));
    println!("{}", b.format(u32::MAX));
    println!("{}", b.format(i32::MIN));
    println!("{}", b.format(u64::MAX));
    println!("{}", b.format(i64::MIN));
    println!("{}", b.format(usize::MAX));
    println!("{}", b.format(isize::MIN));
    println!("{}", b.format(u128::MAX));
    println!("{}", b.format(i128::MIN));
    let owned = b.format(-12).to_owned();
    println!("{owned}");
    println!("{}", b.format(70).as_bytes().len());
}

fn main() {
    integers();
    for x in [0.0, -0.0, 1.0, -1.5, 0.1, 0.3, 100.0, 1234.5, f64::MIN_POSITIVE, f64::MAX, f64::MIN, f64::EPSILON, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        near(x);
    }
    double(f64::from_bits(1));
    single(f32::from_bits(1));
    near(f32::MAX as f64);
    near(f32::MIN_POSITIVE as f64);
    near(9007199254740992.0);
    near(16777216.0);
    // Powers of ten, the borders of the exponent form among them.
    let mut up = 1.0f64;
    let mut down = 1.0f64;
    for _ in 0..40 {
        near(up);
        near(down);
        near(up * 9.999999999999999);
        up *= 10.0;
        down /= 10.0;
    }
    let mut two = 1.0f64;
    let mut half = 1.0f64;
    for _ in 0..80 {
        near(two);
        near(half);
        two *= 2.0;
        half /= 2.0;
    }
    let mut state = 0x243f6a8885a308d3u64;
    for _ in 0..RANDOM {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        double(f64::from_bits(state));
        single(f32::from_bits((state >> 16) as u32));
    }
}
