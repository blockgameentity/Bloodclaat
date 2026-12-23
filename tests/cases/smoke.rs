//! The smallest case: integers, a loop, a match and text.
fn kind(n: u32) -> &'static str {
    match n % 3 {
        0 => "fizz",
        1 => "one",
        _ => "two",
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut sum: u32 = 4_294_967_290;
    for i in 0..5u32 {
        sum = sum.wrapping_add(i);
        out.push_str(&format!("{} {} {}\n", i, kind(i), sum));
    }
    out
}
