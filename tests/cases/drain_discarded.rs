// `Vec::drain` whose items nothing takes removes the range.
fn trimmed(mut v: Vec<u32>, keep: usize) -> Vec<u32> {
    v.drain(..v.len().saturating_sub(keep));
    v
}

pub fn run() -> String {
    let mut words: Vec<String> = ["a", "b", "c", "d", "e"].iter().map(|s| s.to_string()).collect();
    words.drain(1..3);
    let mut n = vec![1, 2, 3, 4, 5, 6];
    n.drain(..=1);
    n.drain(3..);
    let mut all = vec![7, 8];
    all.drain(..);
    format!("{words:?} {n:?} {all:?} {:?} {:?}", trimmed(vec![1, 2, 3], 2), trimmed(vec![1], 2))
}
