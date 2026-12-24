//@ gap: an iterator of borrows given to a function that answers with them
// The object owns copies of what Rust borrows.
struct Named {
    name: String,
    size: u32,
}

fn two<T>(mut x: impl Iterator<Item = T>) -> Option<(T, T)> {
    let a = x.next()?;
    let b = x.next()?;
    Some((a, b))
}

fn large<'a>(all: &'a [Named], least: u32) -> Option<(&'a Named, &'a Named)> {
    two(all.iter().filter(|x| {
        println!("look {}", x.name);
        x.size > least
    }))
}

fn main() {
    let all = vec![
        Named { name: "a".to_string(), size: 1 },
        Named { name: "b".to_string(), size: 5 },
        Named { name: "c".to_string(), size: 7 },
    ];
    if let Some((x, y)) = large(&all, 2) {
        println!("{} {}", x.name, y.name);
    }
}
