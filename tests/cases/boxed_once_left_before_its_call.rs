use std::sync::Arc;
struct S { name: String }
impl Drop for S { fn drop(&mut self) { println!("drop {}", self.name); } }
fn boxed(text: &str, f: Box<dyn FnOnce(u32) -> u32>) -> Result<u32, std::num::ParseIntError> {
    let n: u32 = text.parse()?;
    Ok(f(n))
}
fn early(yes: bool, f: Box<dyn FnOnce() -> usize>) -> usize {
    if yes { println!("early"); return 0; }
    let n = f();
    println!("late");
    n
}
fn outer(yes: bool, f: Box<dyn FnOnce() -> usize>) -> usize {
    let n = early(yes, f);
    println!("outer");
    n
}
fn s(n: &str) -> Arc<S> { Arc::new(S { name: n.to_string() }) }
fn main() {
    for text in ["x", "4"] {
        let h = s("boxed");
        println!("{}", boxed(text, Box::new(move |n| n + h.name.len() as u32)).is_ok());
    }
    for yes in [true, false] {
        let h = s("handed on");
        println!("{}", outer(yes, Box::new(move || h.name.len())));
    }
}
