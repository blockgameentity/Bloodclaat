// `impl Trait` parameters given a `char` and a `u32`, one type in Blood: each reaches its own impl.
trait Width {
    fn width(&self) -> u32;
}
impl Width for u32 {
    fn width(&self) -> u32 {
        32
    }
}
impl Width for char {
    fn width(&self) -> u32 {
        7
    }
}
fn one(a: impl Width) -> String {
    a.width().to_string()
}
fn two(a: impl Width, b: impl Width) -> String {
    format!("{} {}", a.width(), b.width())
}
fn dropped(a: impl Width, b: impl Width, s: impl Fn(u8) -> u8) -> String {
    format!("{} {} {}", a.width(), b.width(), s(1))
}
fn main() {
    println!("{} {}", one(1u32), one('a'));
    println!("{} | {}", two(1u32, 'a'), two('a', 1u32));
    println!("{}", dropped(1u32, 'a', |x| x + 1));
}
