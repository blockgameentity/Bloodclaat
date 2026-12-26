// The entry of a map with the greatest value, whose key is lent and then copied: a cloud picked for a file.
use std::collections::BTreeMap;

pub fn choose(room: &BTreeMap<String, u64>, left: &BTreeMap<String, u64>, size: u64) -> Option<String> {
    room.iter()
        .filter(|(n, free)| **free >= size && left.get(*n).copied().unwrap_or(0) >= size)
        .max_by_key(|(_, free)| **free)
        .map(|(n, _)| n.clone())
}

fn least(room: &BTreeMap<String, u64>) -> Option<String> {
    room.iter().min_by_key(|(_, free)| **free).map(|(n, free)| format!("{n}{free}"))
}

fn first_over(room: &BTreeMap<String, u64>, size: u64) -> Option<(String, u64)> {
    room.iter().find(|(_, free)| **free > size).map(|(n, free)| (n.clone(), *free))
}

fn last(room: &BTreeMap<String, u64>) -> Option<String> {
    let (n, _) = room.iter().last()?;
    Some(n.to_string())
}

fn longest(names: &[(String, u8)]) -> Option<String> {
    names.iter().map(|(n, k)| (n, *k)).max_by_key(|(n, _)| n.len()).map(|(n, _)| n.clone())
}

pub fn run() -> String {
    let room = BTreeMap::from([("big".to_owned(), 100), ("even".to_owned(), 100), ("small".to_owned(), 20)]);
    let left = BTreeMap::from([("big".to_owned(), 5), ("even".to_owned(), 5), ("small".to_owned(), 50)]);
    let none = BTreeMap::new();
    let names = [("ab".to_owned(), 1), ("abcd".to_owned(), 2), ("wxyz".to_owned(), 3)];
    let picked: Vec<_> = [10, 3, 30].iter().map(|n| choose(&room, &left, *n)).collect();
    format!(
        "{picked:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        choose(&none, &left, 0),
        least(&room),
        least(&none),
        first_over(&room, 20),
        last(&room),
        last(&none),
        longest(&names),
    )
}
