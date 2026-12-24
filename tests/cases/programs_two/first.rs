// Two programs in one list: each has a `main` of its own, and ends with its own status.
fn main() {
    println!("{}", shared::greet("first"));
    std::process::exit(3);
}
