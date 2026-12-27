//! A crate of the same tree as the program, in a Cargo package of its own.
pub mod marks;

pub fn count(text: &str) -> usize {
    text.chars().filter(|c| marks::is_mark(*c)).count()
}
