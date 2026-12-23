//! `Result::and`, `Result::or` and `Option::xor`: both sides run, in order.
fn o(n: u32) -> Option<u32> {
    println!("o {n}");
    if n % 3 == 0 { None } else { Some(n) }
}
fn e(n: u32) -> Result<u32, u32> {
    println!("e {n}");
    if n % 2 == 0 { Ok(n) } else { Err(n) }
}
pub fn run() -> String {
    let mut out = String::new();
    for a in 0..4 {
        for b in 0..4 {
            let x = o(a).xor(o(b));
            let y = e(a).and(e(b));
            let z = e(a).or(e(b));
            out.push_str(&format!("{x:?} {y:?} {z:?}\n"));
        }
    }
    out
}
