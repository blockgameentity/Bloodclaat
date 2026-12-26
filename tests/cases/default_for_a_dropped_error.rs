// `unwrap_or_default` of a `Result` whose error has drop work, which ends there.
struct Failure(String);

impl Drop for Failure {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn read(n: i32) -> Result<i32, Failure> {
    if n > 0 { Ok(n * 2) } else { Err(Failure(format!("of {n}"))) }
}

fn main() {
    for n in [1, -1, 3] {
        let text = read(n).map(|v| format!("<{v}>")).unwrap_or_default();
        println!("{n} {text:?}");
    }
    println!("{}", read(-5).unwrap_or_default() + read(4).unwrap_or_default());
}
