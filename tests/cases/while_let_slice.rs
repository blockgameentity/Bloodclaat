struct Block {
    preds: Vec<usize>,
}

/// `b` is read before the list it lies in is assigned.
fn chain(blocks: &[Block], from: usize) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut at = vec![from];
    while let [b] = at[..] {
        if chain.contains(&b) {
            break;
        }
        chain.push(b);
        at = blocks[b].preds.clone();
    }
    chain
}

/// The same with a condition after the pattern, and with `if let`.
fn guarded(blocks: &[Block], from: usize) -> (usize, usize) {
    let mut at = vec![from];
    let mut sum = 0;
    while let [b] = at[..] && b > 0 {
        sum += b;
        at = blocks[b].preds.clone();
        sum += b * 10;
    }
    let mut last = 0;
    if let [a, c] = at[..] {
        at.clear();
        last = a * 100 + c;
    } else if let [a] = at[..] && a < 5 {
        at.push(a);
        last = a + 1000;
    }
    (sum, last + at.len() * 100000)
}

pub fn run() -> String {
    let blocks = [
        Block { preds: vec![] },
        Block { preds: vec![0] },
        Block { preds: vec![1] },
        Block { preds: vec![1, 2] },
        Block { preds: vec![3] },
        Block { preds: vec![4] },
    ];
    let mut out = String::new();
    for from in 0..blocks.len() {
        out.push_str(&format!("{:?} {:?}\n", chain(&blocks, from), guarded(&blocks, from)));
    }
    out
}
