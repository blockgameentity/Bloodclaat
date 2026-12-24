const WINDOW: usize = 4;

#[derive(Clone, Debug)]
struct Block {
    n: u32,
}

fn pick<'a, T>(i: usize, r: usize, history: &'a [T], dictionary: &'a [T], zero: &'a T) -> &'a T {
    match r {
        0 => zero,
        r if r <= i => &history[(i - r) % WINDOW],
        r => &dictionary[r - i - 1],
    }
}

fn longer<'a>(a: &'a Block, b: &'a Block) -> &'a Block {
    if a.n >= b.n { a } else { b }
}

fn main() {
    let history = vec![Block { n: 1 }, Block { n: 2 }];
    let dictionary = vec![Block { n: 7 }, Block { n: 8 }];
    let zero = Block { n: 0 };
    for r in 0..4 {
        println!("{:?}", pick(1, r, &history, &dictionary, &zero));
    }
    let b = longer(&history[0], &dictionary[1]);
    println!("{}", b.n);
}
