use std::collections::HashMap;

fn main() {
    let mut by_name: HashMap<String, [u64; 4]> = HashMap::new();
    by_name.insert("a".to_string(), [1, 2, 3, 4]);
    println!("{:?}", by_name["a"]);
    let row = by_name["a"];
    println!("{:?} {:?}", row, &row[1..]);
}
