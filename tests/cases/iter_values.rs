use std::path::Path;

fn main() {
    for path in ["/a/b/c", "a/b", "/", "", "a/"] {
        let all: Vec<&Path> = Path::new(path).ancestors().collect();
        println!("{path:?} {all:?}");
    }
    let found = Path::new("/x/y/z").ancestors().find(|p| p.ends_with("x"));
    println!("{found:?}");

    let order = [3u8, 1, 4];
    let none: [u8; 0] = [];
    for (i, o) in (0..8u32).zip(order.iter().cycle()) {
        println!("{i} {o}");
    }
    println!("{}", (0..5u32).zip(none.iter().cycle()).count());
    let taken: Vec<u8> = order.iter().cycle().skip(2).take(5).copied().collect();
    println!("{taken:?}");
    for (i, o) in none.iter().cycle().enumerate() {
        println!("never {i} {o}");
    }
}
