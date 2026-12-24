pub fn run() {
    let code = codes::Code::new(2);
    println!("{code} {}", code.raw());
}

fn main() {
    run();
}
