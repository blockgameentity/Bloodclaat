#[derive(Debug, Default)]
struct Item {
    n: u64,
    tags: Vec<String>,
}

#[derive(Debug)]
struct Store {
    names: Vec<String>,
    vals: Vec<Item>,
    other: Item,
    hits: u64,
}

impl Store {
    /// Which place is answered is only known as it runs: a field, or an element found by a loop.
    fn slot(&mut self, k: &str) -> Option<&mut Item> {
        self.hits += 1;
        if k == "other" {
            return Some(&mut self.other);
        }
        for i in 0..self.names.len() {
            if self.names[i] == k {
                return Some(&mut self.vals[i]);
            }
        }
        None
    }

    fn slot_or_add(&mut self, k: &str) -> &mut Item {
        if k.is_empty() {
            return &mut self.other;
        }
        for i in 0..self.names.len() {
            if self.names[i] == k {
                return &mut self.vals[i];
            }
        }
        self.names.push(k.to_string());
        self.vals.push(Item::default());
        self.vals.last_mut().unwrap()
    }
}

fn mark(item: &mut Item, tag: &str) -> u64 {
    item.tags.push(tag.to_string());
    item.n += 1;
    item.n
}

fn bump(s: &mut Store, k: &str) -> Option<u64> {
    let item = s.slot(k)?;
    item.n += 10;
    let seen = mark(item, "bump");
    if seen > 11 {
        return None;
    }
    item.tags.push("kept".into());
    Some(seen)
}

fn main() {
    let mut s = Store { names: vec!["a".into(), "b".into()], vals: vec![Item::default(), Item::default()], other: Item::default(), hits: 0 };
    if let Some(item) = s.slot("b") {
        item.n += 2;
        item.tags.push("if".into());
    }
    println!("{s:?}");
    println!("{:?} {:?} {:?} {:?}", bump(&mut s, "a"), bump(&mut s, "a"), bump(&mut s, "zz"), bump(&mut s, "other"));
    println!("{s:?}");
    s.slot("a").unwrap().n = 100;
    let x = s.slot_or_add("c");
    x.tags.push("new".into());
    x.n += 1;
    println!("{}", s.names.len());
    s.slot_or_add("c").n += 1;
    s.slot_or_add("").tags.clear();
    match s.slot("c") {
        Some(c) => println!("{}", mark(c, "match")),
        None => println!("none"),
    }
    println!("{s:?}");
}
