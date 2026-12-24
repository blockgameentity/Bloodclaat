use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut hash: HashMap<u32, String> = HashMap::new();
    hash.insert(1, "one".to_string());
    let mut tree = BTreeMap::new();
    tree.insert("k".to_string(), 2u64);
    let list = vec!["a".to_string(), "b".to_string()];
    println!("{:?} {:?}", hash.get(&1), hash.get(&2));
    println!("{:#?}", hash.get(&1));
    println!("{:?}", tree.get("k"));
    println!("{:?} {:?}", list.first(), list.last());
    println!("{:?} {:#?}", list.get(1), list.get(7));
    let held: Option<String> = Some("h".to_string());
    println!("{:?} {:#?}", held.as_ref(), held.as_ref());
    let good: Result<String, String> = Ok("y".to_string());
    let bad: Result<String, String> = Err("n".to_string());
    println!("{:?} {:?} {:#?}", good.as_ref(), bad.as_ref(), good.as_ref());
    let pair: Option<(&u32, &String)> = hash.iter().next();
    println!("{:?} {:#?}", pair, pair);
    pairs("t", &Point { name: "p".to_string() });
    kept(&hash, &[Point { name: "q".to_string() }]);
}

#[derive(Debug)]
struct Point {
    name: String,
}

pub fn pairs(text: &str, point: &Point) {
    let pair = (text, point, &point.name);
    println!("{:?} {:#?}", pair, pair);
}

pub fn kept(map: &HashMap<u32, String>, points: &[Point]) {
    println!("{:?} {:?}", map.get(&1), map.get(&3));
    println!("{:?} {:?}", points.first(), points.get(1));
}
