pub fn run() -> String {
    let v = vec![vec![1u32, 2], vec![3, 4], vec![5]];
    let a: Vec<u32> = v.iter().flatten().copied().take(3).collect();
    let b: Vec<u32> = v.iter().flat_map(|x| x.iter().copied()).take(1).collect();
    let mut seen = Vec::new();
    for x in v.iter().flatten().map(|x| x * 10).take(3) {
        seen.push(x);
    }
    let c: u32 = v.iter().flatten().take(3).sum();
    let d: Vec<u32> = v.iter().flatten().copied().take(0).collect();
    let e: Vec<u32> = v.iter().flatten().copied().take(4).take(2).collect();
    let f: Vec<u32> = v.iter().take(2).flatten().copied().take(9).collect();
    let mut order = Vec::new();
    let g: Vec<u32> = v
        .iter()
        .flat_map(|x| {
            order.push(100 + x[0]);
            x.iter().copied()
        })
        .take(2)
        .collect();
    format!("{a:?} {b:?} {seen:?} {c} {d:?} {e:?} {f:?} {g:?} {order:?}")
}
