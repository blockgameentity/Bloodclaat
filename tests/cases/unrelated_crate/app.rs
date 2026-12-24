//! A program built beside a crate it does not depend on: its `main` is still the one run.
fn main() {
    println!("the program ran");
    std::process::exit(3)
}
