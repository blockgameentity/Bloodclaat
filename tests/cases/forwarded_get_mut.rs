use std::collections::{BTreeMap, HashMap};
struct Store {
    inner: BTreeMap<String, Vec<u32>>,
    by_id: HashMap<u32, String>,
    rows: Vec<Vec<u32>>,
}
impl Store {
    fn get_mut(&mut self, k: &str) -> Option<&mut Vec<u32>> {
        self.inner.get_mut(k)
    }
    fn name(&mut self, id: u32) -> Option<&mut String> {
        self.by_id.get_mut(&id)
    }
    fn row(&mut self, i: usize) -> Option<&mut Vec<u32>> {
        self.rows.get_mut(i)
    }
    fn last(&mut self) -> Option<&mut Vec<u32>> {
        self.rows.last_mut()
    }
}
struct Doc {
    map: Store,
}
fn key(n: u8) -> String {
    println!("key {n}");
    format!("k{n}")
}
fn use_it(d: &mut Doc) -> Result<usize, String> {
    if let Some(v) = d.map.get_mut("k1") {
        v.push(1);
    }
    if let Some(v) = d.map.get_mut(&key(1)) {
        v.push(11);
    }
    let n = d.map.inner.len();
    let Some(r) = d.map.row(0) else { return Ok(n) };
    r.push(2);
    r.push(3);
    if let Some(s) = d.map.name(7) {
        s.push('!');
    }
    match d.map.last() {
        Some(r) => r.push(8),
        None => return Err("none".to_string()),
    }
    d.map.row(1).ok_or_else(|| "no row 1".to_string())?.push(5);
    Ok(n + d.map.rows[0].len())
}
fn main() {
    let mut d = Doc { map: Store { inner: BTreeMap::new(), by_id: HashMap::new(), rows: vec![vec![9]] } };
    d.map.inner.insert("k1".to_string(), vec![]);
    d.map.by_id.insert(7, "seven".to_string());
    println!("{:?}", use_it(&mut d));
    d.map.rows.push(vec![]);
    println!("{:?}", use_it(&mut d));
    println!("{:?} {:?} {:?}", d.map.inner, d.map.rows, d.map.by_id.get(&7).cloned());
}
