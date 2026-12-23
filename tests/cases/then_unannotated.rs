//! `bool::then` and `then_some` where nothing around writes the `Option`'s type.
fn say(n: u32) -> u32 {
    println!("say {n}");
    n
}
pub fn run() -> String {
    let mut out = String::new();
    for i in 0..4u32 {
        let a = match (i > 1).then(|| say(i)) {
            Some(v) => v,
            None => 9,
        };
        let b = (i % 2 == 0).then_some(say(i + 10)).map_or(say(i + 20), |v| v + 1);
        let c = if let Some(v) = (i > 2).then(|| say(i + 30)) { v } else { 1 };
        out.push_str(&format!("{a} {b} {c} {}\n", (i > 0).then(|| say(i + 40)).is_some()));
    }
    out
}
