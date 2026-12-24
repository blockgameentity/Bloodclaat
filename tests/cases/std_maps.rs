use std::collections::HashMap;



fn main() {
    let mut cool: HashMap<u32, (u64, u32)> = (0..6).map(|k| (k, (u64::from(k) * 10, k % 2))).collect();
    cool.retain(|_, &mut (until, strike)| strike != 0 || until > 20);
    let mut left: Vec<u32> = cool.keys().copied().collect();
    left.sort();
    println!("{left:?}");
    let mut rows: Vec<(u32, u64)> = cool.drain().map(|(k, (until, _))| (k, until)).collect();
    rows.sort();
    println!("{rows:?} {}", cool.len());
    let words: Vec<u32> = vec![1, 258];
    let bytes: Vec<u8> = words.iter().copied().flat_map(u32::to_le_bytes).collect();
    let mut out = Vec::new();
    out.extend("ab".encode_utf16().flat_map(u16::to_be_bytes));
    println!("{bytes:?} {out:?}");
}
