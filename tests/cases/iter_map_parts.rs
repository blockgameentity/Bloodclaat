// A map's iterators held in fields, stepped from either end.
use std::collections::{btree_map, btree_set, hash_map, hash_set, BTreeMap, BTreeSet, HashMap, VecDeque};

struct A<'a> {
    values: btree_map::Values<'a, u32, u32>,
    keys: btree_map::Keys<'a, u32, u32>,
}
struct B {
    keys: btree_map::IntoKeys<u32, u32>,
    values: btree_map::IntoValues<u32, u32>,
}
struct C<'a> {
    set: btree_set::Iter<'a, u32>,
    hset: hash_set::Iter<'a, u32>,
    hmap: hash_map::Iter<'a, u32, u32>,
    dq: std::collections::vec_deque::Iter<'a, u32>,
}
struct D {
    set: btree_set::IntoIter<u32>,
    hmap: hash_map::IntoIter<u32, u32>,
    dq: std::collections::vec_deque::IntoIter<u32>,
    arr: std::array::IntoIter<u32, 2>,
}

impl<'a> A<'a> {
    fn one(&mut self) -> String {
        format!("{:?} {:?} {:?}", self.values.next(), self.keys.next_back(), self.values.next_back())
    }
}
impl B {
    fn one(&mut self) -> String {
        format!("{:?} {:?}", self.keys.next(), self.values.next_back())
    }
}
impl<'a> C<'a> {
    fn one(&mut self) -> String {
        format!("{:?} {:?} {:?} {:?}", self.set.next_back(), self.hset.next(), self.hmap.next(), self.dq.next_back())
    }
}
impl D {
    fn one(&mut self) -> String {
        format!("{:?} {:?} {:?} {:?}", self.set.next(), self.hmap.next(), self.dq.next(), self.arr.next_back())
    }
}

fn main() {
    let m: BTreeMap<u32, u32> = [(1, 2), (3, 4)].into_iter().collect();
    let s: BTreeSet<u32> = [5, 6].into_iter().collect();
    let hs: std::collections::HashSet<u32> = [7].into_iter().collect();
    let hm: HashMap<u32, u32> = [(8, 9)].into_iter().collect();
    let dq: VecDeque<u32> = [1, 2, 3].into_iter().collect();
    let mut a = A { values: m.values(), keys: m.keys() };
    println!("{}", a.one());
    let mut b = B { keys: m.clone().into_keys(), values: m.clone().into_values() };
    println!("{}", b.one());
    let mut c = C { set: s.iter(), hset: hs.iter(), hmap: hm.iter(), dq: dq.iter() };
    println!("{}", c.one());
    println!("{}", c.one());
    let mut d = D { set: s.clone().into_iter(), hmap: hm.clone().into_iter(), dq: dq.clone().into_iter(), arr: [4, 5].into_iter() };
    println!("{}", d.one());
}
