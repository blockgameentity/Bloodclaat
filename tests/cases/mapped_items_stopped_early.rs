fn first(items: impl IntoIterator<Item = u32>) -> Option<u32> {
    for x in items {
        return Some(x);
    }
    None
}

fn tenfold(x: &u32) -> u32 {
    let limits = [10];
    x * limits[(*x as usize) - 1]
}

fn main() {
    let list = vec![1, 2, 3];
    println!("{:?}", first(list.iter().map(tenfold)));
}
