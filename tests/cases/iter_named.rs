struct Tag {
    n: u32,
}

impl Tag {
    fn new(n: u32) -> Tag {
        println!("new {n}");
        Tag { n }
    }
}

fn small(x: &u32) -> bool {
    println!("small {x}");
    *x < 4
}

fn double(x: u32) -> u32 {
    println!("double {x}");
    x * 2
}

fn two(mut x: impl Iterator<Item = u32>) -> u32 {
    let a = x.next().unwrap_or(0);
    let b = x.next().unwrap_or(0);
    a * 100 + b
}

pub fn run() -> String {
    let v = vec![1u32, 2, 3, 4, 5];
    let a = two(v.iter().copied().filter(small).map(double));
    let mut tags = v.iter().copied().map(Tag::new);
    let mut step = || tags.next().map(|t| t.n);
    let b = step();
    let c = step();
    format!("{a} {b:?} {c:?}")
}
