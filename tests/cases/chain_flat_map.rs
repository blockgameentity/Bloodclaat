// Chains whose sides flatten: listed before the loop, as their closures only read.
struct Block { phis: Vec<u32>, insts: Vec<Vec<(u32, u32)>> }
fn main() {
    let inputs: Vec<(u32, u32)> = vec![(1, 2), (3, 4)];
    let blocks = vec![Block { phis: vec![5, 9], insts: vec![vec![(0, 7)], vec![(0, 11), (1, 3)]] }];
    let max = inputs.iter().map(|i| i.1)
        .chain(blocks.iter().flat_map(|b| b.phis.iter().copied().chain(b.insts.iter().flat_map(|i| i.iter().map(|w| w.1)))))
        .max();
    println!("{max:?}");
    let extra: Option<Vec<u32>> = Some(vec![10, 20]);
    let more = [30u32];
    let firsts = extra.iter().flatten().map(|&l| (l, true)).chain(more.iter().map(|&l| (l, false)));
    for (at, inside) in firsts { println!("{at} {inside}"); }
    let spirv: Vec<Vec<String>> = vec![vec!["a".to_string()], vec!["b".to_string()]];
    let extra_names = vec!["c".to_string()];
    let blobs = extra_names.iter().map(|s| s.as_str()).chain(spirv.iter().flat_map(|p| p.iter().map(|s| s.as_str())));
    for blob in blobs { println!("{blob}"); }
}
