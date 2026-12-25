use std::collections::HashSet;
use std::hash::{Hash, Hasher};

struct Bag<T> {
    items: Vec<T>,
}

impl<T: PartialEq> PartialEq for Bag<T> {
    fn eq(&self, other: &Self) -> bool {
        self.items.len() == other.items.len() && self.items.iter().all(|i| other.items.contains(i))
    }
}

impl<T: PartialEq> Eq for Bag<T> {}

impl<T> Hash for Bag<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.items.len().hash(state);
    }
}

#[derive(PartialEq, Eq, Hash)]
enum Value {
    Null,
    Number(u64),
    List(Bag<u64>),
    Named { name: String, held: Bag<u64> },
}

fn bag(items: &[u64]) -> Bag<u64> {
    Bag { items: items.to_vec() }
}

fn main() {
    let all = [
        Value::Null,
        Value::Number(3),
        Value::List(bag(&[1, 2])),
        Value::List(bag(&[2, 1])),
        Value::List(bag(&[2, 3])),
        Value::Named { name: "a".to_string(), held: bag(&[4]) },
        Value::Named { name: "b".to_string(), held: bag(&[4]) },
    ];
    for a in &all {
        let row: Vec<u8> = all.iter().map(|b| u8::from(a == b)).collect();
        println!("{row:?}");
    }
    let mut seen = HashSet::new();
    println!("{}", seen.insert(Value::Number(3)));
    println!("{}", seen.insert(Value::Number(3)));
    println!("{}", seen.insert(Value::Null));
    println!("{}", seen.insert(Value::List(bag(&[1, 2]))));
    println!("{}", seen.insert(Value::List(bag(&[1, 2]))));
    println!("{}", seen.insert(Value::Named { name: "a".to_string(), held: bag(&[4]) }));
    println!("{}", seen.len());
}
