//! Uses one of two generators of another crate; the other one's drop is written all the same.
pub fn run() -> String {
    let mut rng = blocks::Rng20::new(7);
    let first = rng.next();
    format!("{first} {}", rng.next())
}
