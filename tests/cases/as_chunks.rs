fn sum(bytes: &[u8]) -> (u32, usize) {
    let mut total = 0;
    for chunk in bytes.as_chunks::<4>().0 {
        total += u32::from_le_bytes(*chunk);
    }
    let pairs = bytes.as_chunks::<2>().0;
    for (at, pair) in pairs.iter().enumerate() {
        total += u32::from(pair[0]) * at as u32 + u32::from(pair[1]);
    }
    (total, pairs.len())
}

fn main() {
    let data: Vec<u8> = (1..=11).collect();
    println!("{:?} {:?}", sum(&data), sum(&data[..3]));
    let words: [u32; 7] = [5, 6, 7, 8, 9, 10, 11];
    let threes = words[1..].as_chunks::<3>().0;
    println!("{} {:?} {:?}", threes.len(), threes[1], threes.iter().map(|t| t[0]).collect::<Vec<_>>());
}
