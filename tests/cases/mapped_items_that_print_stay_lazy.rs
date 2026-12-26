fn all(items: impl IntoIterator<Item = u32>) -> Vec<u32> {
    let mut v = Vec::new();
    v.extend(items);
    v
}

fn shout(x: &u32) -> u32 {
    println!("shout {x}");
    *x
}

fn doubled(x: &u32) -> u32 {
    let one = [*x];
    let said: Vec<u32> = one.iter().map(shout).collect();
    said[0] * 2
}

fn main() {
    let list = vec![1, 2, 3];
    println!("{:?}", all(list.iter().map(doubled)));
}
