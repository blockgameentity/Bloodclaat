#[derive(Debug)]
struct Seen<'a, T> {
    last: Option<&'a T>,
    count: u32,
}

fn show<T: std::fmt::Debug>(value: &T) {
    let some = Seen { last: Some(value), count: 1 };
    println!("{some:?}");
    let none: Seen<'_, T> = Seen { last: None, count: 0 };
    println!("{none:?}");
}

fn main() {
    show(&7u32);
    show(&String::from("held"));
}
