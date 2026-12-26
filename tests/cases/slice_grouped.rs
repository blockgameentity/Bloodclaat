fn main() {
    let lists: [&[(u32, u32)]; 4] = [&[(1, 2), (1, 3), (2, 4), (3, 5), (3, 6)], &[], &[(7, 7)], &[(1, 1), (2, 2), (1, 3)]];
    for seen in lists {
        for group in seen.chunk_by(|a, b| a.0 == b.0) {
            println!("{} {}", group[0].0, group.len());
        }
        println!("{}", seen.chunk_by(|a, b| a.1 != b.1).count());
    }
}
