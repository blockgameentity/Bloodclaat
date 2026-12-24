use std::collections::{HashMap, HashSet};
mod names {
    use std::collections::{HashMap, HashSet};
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Map { pub a: u32 }
    #[derive(Debug, Clone)]
    pub struct Set { pub b: u32 }
    #[derive(Debug)]
    pub struct Option(pub u32);
    #[derive(Debug)]
    pub struct Result { pub ok: bool }
    #[derive(Debug)]
    pub struct Box<T> { pub held: T }
    pub fn named(xs: &[u32]) -> (Option, Result, Box<u32>) {
        let first = xs.first().copied();
        let checked: std::result::Result<u32, ()> = first.ok_or(());
        let boxed = std::boxed::Box::new(5);
        (Option(first.unwrap_or(0)), Result { ok: checked.is_ok() }, Box { held: *boxed })
    }
    #[derive(Debug)]
    pub enum Vec { One(u32), Many { n: u32 } }
    impl Map {
        pub fn new(a: u32) -> Map { Map { a } }
        pub fn twice(&self) -> Self { Map::new(self.a * 2) }
    }
    pub fn both(m: &mut HashMap<u32, u32>, s: &mut HashSet<u32>) -> (Map, Set) {
        let mut own: HashMap<u32, u32> = HashMap::new();
        own.insert(1, 2);
        let seen: HashSet<u32> = [3, 4].into_iter().collect();
        m.extend(own);
        s.extend(seen);
        (Map::new(m.len() as u32), Set { b: s.len() as u32 })
    }
}
fn main() {
    let mut m = HashMap::new();
    let mut s = HashSet::new();
    let (a, b) = names::both(&mut m, &mut s);
    println!("{a:?} {b:#?} {:?}", a.twice());
    println!("{:?}", names::named(&[7]));
    println!("{} {:?}", a == names::Map::default(), [names::Vec::One(1), names::Vec::Many { n: 2 }]);
}
