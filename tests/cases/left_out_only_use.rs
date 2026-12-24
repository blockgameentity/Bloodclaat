// What only a side that never runs gave a type to, or changed, keeps its type once the side is left out.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

pub fn run() -> String {
    let mut mask: u8 = Default::default();
    let mut list = Vec::new();
    let mut queue = VecDeque::new();
    let mut map = HashMap::new();
    let mut tree = BTreeMap::new();
    let mut set = HashSet::new();
    let mut spare = Vec::with_capacity(4);
    let mut none = None;
    let mut zero = 0;
    let mut pair = (0, Vec::new());
    if cfg!(any()) {
        mask |= 1u8;
        list.push(1u16);
        queue.push_back(2u32);
        map.insert(3u64, 4i8);
        tree.insert(5i16, 'c');
        set.insert(6u128);
        spare.push(7i64);
        none = Some(8usize);
        zero += 9i32;
        pair.0 += 10u8;
        pair.1.push(11u8);
    }
    format!(
        "{} {} {} {} {} {} {} {} {} {} {}\n",
        mask,
        list.len(),
        queue.len(),
        map.len(),
        tree.len(),
        set.len(),
        spare.len(),
        none.is_some(),
        zero,
        pair.0,
        pair.1.len()
    )
}
