use smallvec::{IntoIter, SmallVec};

pub fn taken(s: SmallVec<u64>) -> u64 {
    s.0.len() as u64
}

fn main() {
    let mut s = SmallVec(Vec::new());
    s.0.push(3u64);
    let i = IntoIter(vec![1u32, 2]);
    let both = Some(i).and(Some(7u8));
    println!("{} {}", taken(s), both.unwrap_or(0));
}
