//! A map walked: by reference, by its names and values, and taken apart.

use http::{HeaderMap, HeaderValue, header};

pub fn run() {
    let mut h = HeaderMap::new();
    h.insert(header::ACCEPT, HeaderValue::from_static("a"));
    h.append("x-a", HeaderValue::from_static("1"));
    h.insert("x-b", HeaderValue::from_static("2"));
    h.append("x-a", HeaderValue::from_static("3"));
    for (name, value) in &h {
        println!("{} {:?}", name, value);
    }
    for (name, value) in h.iter() {
        println!("{} {}", name.as_str(), value.to_str().unwrap());
    }
    let keys: Vec<&str> = h.keys().map(|k| k.as_str()).collect();
    println!("{keys:?} {} {}", h.len(), h.keys_len());
    for v in h.values() {
        println!("{v:?}");
    }
    let mut other = HeaderMap::new();
    for (name, value) in h.into_iter() {
        if let Some(name) = name {
            println!("name {name}");
            other.insert(name, value);
        } else {
            println!("again {value:?}");
        }
    }
    println!("{other:?}");
}
