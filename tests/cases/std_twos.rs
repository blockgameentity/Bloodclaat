use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Once;

static START: Once = Once::new();

fn fresh() -> Vec<u32> {
    vec![7]
}

fn main() {
    let mut m = BTreeMap::from([(2, "b"), (1, "a")]);
    println!("{:?} {:?} {}", m.pop_first(), m.pop_last(), m.len());
    let mut s: BTreeSet<u32> = [3, 1, 2].into_iter().collect();
    println!("{:?} {:?} {:?}", s.pop_first(), s.pop_last(), s);
    let mut q: VecDeque<u32> = (1..6).collect();
    println!("{:?} {:?} {:?}", q.remove(1), q.remove(9), q.iter().collect::<Vec<_>>());
    let mut n = 0;
    for _ in 0..3 {
        START.call_once(|| n += 1);
    }
    let mut lists: HashMap<u8, Vec<u32>> = HashMap::new();
    lists.entry(1).or_insert_with(fresh).push(8);
    lists.entry(1).or_insert_with(Vec::new).push(9);
    println!("{n} {lists:?}");
    let a = vec![1, 2, 3];
    println!("{} {}", a.cmp(&vec![1, 3]).is_lt(), vec!["b"].cmp(&vec!["a", "z"]).is_gt());
    let text = "hello";
    println!("{:?} {:?} {:?}", text.get(1..3), text.get(..9), text.get(2..=2));
    let pair: Option<(u32, u32)> = Some((1, 2));
    let (l, r) = pair.unzip();
    println!("{l:?} {r:?}");
}
