//! Uses a trait and a generic function of a crate called `quote`.
#[derive(Clone)]
struct N(u32);
impl quote::Shown for N {
    fn shown(&self) -> u32 {
        self.0 + 1
    }
}
fn twice<T: Clone + quote::Shown>(t: &T) -> u32 {
    quote::show(t) * 2
}
pub fn run() -> String {
    format!("{}\n", twice(&N(4)))
}
