//! The keys of a map in a list of references, sorted, given to a function and asked for again.
use std::collections::BTreeMap;

const PROVIDER: &str = "unilogin";

fn write_string(s: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(s.as_bytes());
}

fn write_map(map: &BTreeMap<String, u32>, out: &mut Vec<u8>) {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_unstable();
    for (index, key) in keys.into_iter().enumerate() {
        if index != 0 {
            out.push(b',');
        }
        write_string(key, out);
        out.extend_from_slice(map[key].to_string().as_bytes());
    }
}

fn main() {
    let mut out = Vec::new();
    write_map(&BTreeMap::from([("b".to_string(), 1), ("a".to_string(), 2), (PROVIDER.to_string(), 3)]), &mut out);
    println!("{}", String::from_utf8(out).unwrap());
}
