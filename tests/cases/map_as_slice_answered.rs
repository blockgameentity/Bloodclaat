use std::collections::HashMap;
struct Held { lists: HashMap<u32, Vec<u64>> }
impl Held {
    fn direct(&self, k: u32) -> Option<&[u64]> { self.lists.get(&k).map(Vec::as_slice) }
    fn either(&self, k: u32) -> usize {
        let made;
        let found = if let Some(found) = self.direct(k) { found } else { made = vec![u64::from(k)]; &made };
        found.len() + found.contains(&9) as usize
    }
}
fn main() {
    let mut lists = HashMap::new();
    lists.insert(1, vec![9, 2, 3]);
    let held = Held { lists };
    println!("{} {}", held.either(1), held.either(7));
}
