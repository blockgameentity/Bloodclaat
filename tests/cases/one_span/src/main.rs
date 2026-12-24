macros::items!();

fn main() {
    let mut s = State::Busy { left: 5, log: Vec::new() };
    println!("{}", step(&mut s, 2, "a"));
    println!("{}", show(&s));
    println!("{}", step(&mut s, 9, "b"));
    println!("{}", show(&s));
    println!("{}", step(&mut s, 0, "c"));
    println!("{}", show(&s));
    let mut d = State::Done("x".to_string());
    step(&mut d, 1, "again");
    println!("{}", show(&d));
    step(&mut d, 1, "other");
    println!("{}", show(&d));
    let mut rows = vec![vec![1], vec![2, 3], Vec::new()];
    println!("{}", walk(&mut rows, 1));
    println!("{:?}", rows);
}
