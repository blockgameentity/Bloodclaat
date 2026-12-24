fn main() -> std::io::Result<()> {
    println!("{}", shared::greet("second"));
    Err(std::io::Error::other("nothing to read"))
}
