// A bound on an associated type (`K::Kind: KeyKind`) whose supertrait is also what the trait
// declares that type by (`type Kind: Kind<Value = Self>`): both say one bound, of one `Value`.
use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::hash::Hash;

trait Value: Clone + Default + Debug + 'static {
    type Kind: Kind<Value = Self>;
}

trait Kind: Debug + 'static {
    type Value: Value;
    fn name() -> &'static str;
    fn show(value: &Self::Value) -> String;
}

trait KeyKind: Kind {
    fn parse(text: &str) -> Option<Self::Value>;
}

#[derive(Debug)]
struct NumberKind;
#[derive(Debug)]
struct TextKind;

impl Value for u32 {
    type Kind = NumberKind;
}
impl Value for String {
    type Kind = TextKind;
}
impl Kind for NumberKind {
    type Value = u32;
    fn name() -> &'static str { "number" }
    fn show(value: &u32) -> String { format!("#{value}") }
}
impl Kind for TextKind {
    type Value = String;
    fn name() -> &'static str { "text" }
    fn show(value: &String) -> String { format!("'{value}'") }
}
impl KeyKind for NumberKind {
    fn parse(text: &str) -> Option<u32> { text.parse().ok() }
}
impl KeyKind for TextKind {
    fn parse(text: &str) -> Option<String> { Some(text.to_string()) }
}

trait Table {
    fn kinds(&self) -> (&'static str, &'static str);
    fn at(&self, key: &str) -> String;
}

struct Held<T> {
    map: T,
}

impl<K, V> Table for Held<HashMap<K, V>>
where
    K: Value + Eq + Hash,
    K::Kind: KeyKind,
    V: Value,
{
    fn kinds(&self) -> (&'static str, &'static str) { (K::Kind::name(), V::Kind::name()) }
    fn at(&self, key: &str) -> String {
        let Some(key) = K::Kind::parse(key) else { return "no key".to_string() };
        match self.map.get(&key) {
            Some(v) => format!("{} {}", K::Kind::show(&key), V::Kind::show(v)),
            None => "none".to_string(),
        }
    }
}

impl<K, V> Table for Held<BTreeMap<K, V>>
where
    K: Value + Ord,
    K::Kind: KeyKind,
    V: Value,
{
    fn kinds(&self) -> (&'static str, &'static str) { (V::Kind::name(), K::Kind::name()) }
    fn at(&self, key: &str) -> String {
        match K::Kind::parse(key).and_then(|k| self.map.get(&k)) {
            Some(v) => V::Kind::show(v),
            None => "none".to_string(),
        }
    }
}

fn first<K: Value>(keys: &[&str]) -> Vec<String>
where
    K::Kind: KeyKind,
{
    keys.iter().filter_map(|k| K::Kind::parse(k)).map(|k| K::Kind::show(&k)).collect()
}

fn main() {
    let mut hash = HashMap::new();
    hash.insert("a".to_string(), 1u32);
    let mut tree = BTreeMap::new();
    tree.insert(7u32, "seven".to_string());
    let all: Vec<Box<dyn Table>> = vec![Box::new(Held { map: hash }), Box::new(Held { map: tree })];
    for t in &all {
        println!("{:?} {} {} {}", t.kinds(), t.at("a"), t.at("7"), t.at("z"));
    }
    println!("{:?} {:?}", first::<u32>(&["1", "x", "3"]), first::<String>(&["1", "x"]));
}
