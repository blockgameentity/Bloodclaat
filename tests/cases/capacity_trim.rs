// An `if` that asks a list or a map for its room and only gives room back: nothing tells it apart
// from none.
use std::collections::HashMap;

const KEEP: usize = 4;

fn reset(v: &mut Vec<u32>, m: &mut HashMap<u32, u32>) {
    v.clear();
    if v.capacity() > KEEP {
        v.shrink_to(KEEP);
    }
    if m.capacity() > m.len().saturating_mul(4).max(KEEP) {
        m.shrink_to(m.len().saturating_mul(2).max(2));
        m.shrink_to_fit();
    }
}

fn main() {
    let mut v: Vec<u32> = (0..40).collect();
    let mut m: HashMap<u32, u32> = (0..40).map(|x| (x, x)).collect();
    m.remove(&3);
    reset(&mut v, &mut m);
    v.push(1);
    println!("{} {} {:?}", v.len(), m.len(), m.get(&5));
}
