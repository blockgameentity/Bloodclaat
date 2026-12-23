// A generic function that only keeps what it is given needs no bound, whatever Rust bounds it by,
// as the `map` of a parser combinator.
pub struct Kept<G> {
    pub map: G,
    pub at: u8,
}
pub fn keep<G: FnMut(u8) -> u8>(map: G, at: u8) -> Kept<G> {
    Kept { map, at }
}
fn double(n: u8) -> u8 {
    n * 2
}
pub fn run() -> String {
    let k = keep(double, 4);
    format!("{}", k.at)
}
