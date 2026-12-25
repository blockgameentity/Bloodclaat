use std::collections::HashMap;

fn total(of: &[u64]) -> u64 {
    of.iter().sum::<u64>() + of.len() as u64 * 100
}

fn main() {
    let mut list: Vec<u64> = (0..20).map(|i| (i * 7) % 23).collect();
    list.shrink_to(64);
    let mut map: HashMap<u64, u64> = HashMap::new();
    map.insert(1, 2);
    map.shrink_to(8);
    println!("{} {:?}", list.len(), map.get(&1));
    let count = 5;
    list.select_nth_unstable(count);
    list.truncate(count);
    list.sort_unstable();
    println!("{list:?}");
    for wait in [Some(7u64), None] {
        println!("{}", total(wait.as_slice()));
    }
}
