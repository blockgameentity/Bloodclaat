// Debug builders fed from iterators: the program's own, a map's, and a list's.
use std::collections::BTreeMap;
use std::fmt;

struct Count {
    at: u32,
    end: u32,
}

impl Iterator for Count {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.at == self.end {
            return None;
        }
        self.at += 1;
        Some(self.at * 10)
    }
}

struct Pairs(u32);

impl Iterator for Pairs {
    type Item = (u32, bool);

    fn next(&mut self) -> Option<(u32, bool)> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some((self.0, self.0 % 2 == 0))
    }
}

struct Show {
    n: u32,
    list: Vec<(u32, u32)>,
    tree: BTreeMap<u32, &'static str>,
}

impl fmt::Debug for Show {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(Count { at: 0, end: self.n }).finish()?;
        f.debug_set().entries(self.list.iter()).finish()?;
        f.debug_map().entries(self.list.iter().map(|(k, v)| (*v, *k))).finish()?;
        f.debug_map().entries(Pairs(self.n)).finish()?;
        f.debug_map().entries(self.tree.iter()).finish()
    }
}

fn main() {
    let mut tree = BTreeMap::new();
    tree.insert(2, "two");
    tree.insert(1, "one");
    let s = Show { n: 3, list: vec![(1, 2), (3, 4)], tree };
    println!("{:?}", s);
    println!("{:#?}", s);
}
