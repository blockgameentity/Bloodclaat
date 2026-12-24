use std::borrow::Borrow;
use std::borrow::Cow;

struct Table {
    keys: Vec<String>,
    last: Option<Box<u32>>,
}

fn pulled(raw: &[u8], own: bool) -> Cow<'_, [u8]> {
    if own {
        Cow::Owned(raw.iter().map(|b| b + 1).collect())
    } else {
        Cow::Borrowed(raw)
    }
}

fn sum(bytes: &[u8]) -> u32 {
    bytes.iter().map(|&b| b as u32).sum()
}

fn find(t: &Table, key: &str) -> Option<usize> {
    for (i, k) in t.keys.iter().enumerate() {
        let k: &str = k.borrow();
        if k == key {
            return Some(i);
        }
    }
    None
}

fn main() {
    let raw = [1u8, 2, 3];
    for own in [false, true] {
        let tiled = pulled(&raw, own);
        let slice: &[u8] = tiled.as_ref();
        println!("{} {}", sum(slice), sum(tiled.as_ref()));
    }
    let t = Table {
        keys: vec!["a".to_string(), "b".to_string()],
        last: Some(Box::new(7)),
    };
    println!("{:?} {:?}", find(&t, "b"), find(&t, "c"));
    let last: Option<&u32> = t.last.as_ref().map(Box::as_ref);
    println!("{:?}", last);
    for k in &t.keys {
        let k: &str = k.borrow();
        if k == "a" {
            println!("first");
        }
    }
}
