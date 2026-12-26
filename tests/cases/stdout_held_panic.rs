// What standard output still holds is written when the program panics.
fn main() {
    println!("a line");
    print!("half a line");
    let none: Option<u32> = std::env::args().nth(9).map(|_| 1);
    println!("{}", none.unwrap());
}
