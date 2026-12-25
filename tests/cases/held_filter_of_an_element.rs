struct Phi {
    args: Vec<u64>,
}

struct Block {
    preds: Vec<usize>,
    phis: Vec<Phi>,
}

fn goes(blocks: &[Block], w: &[bool]) -> u64 {
    let order: Vec<usize> = (0..blocks.len()).collect();
    let mut total = 0;
    for &b in order.iter().filter(|&&b| w[b]) {
        let block = &blocks[b];
        for phi in &block.phis {
            let args = block.preds.iter().zip(&phi.args).filter(|(q, _)| w[**q]);
            total += args.map(|(_, &a)| a * 2).max().unwrap_or_default();
        }
    }
    total
}

fn main() {
    let blocks = vec![
        Block { preds: vec![0, 1], phis: vec![Phi { args: vec![4, 9] }] },
        Block { preds: vec![1], phis: vec![Phi { args: vec![7] }] },
    ];
    println!("{} {}", goes(&blocks, &[true, false]), goes(&blocks, &[true, true]));
}
