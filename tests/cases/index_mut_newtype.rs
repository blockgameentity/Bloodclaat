use std::ops::{Index, IndexMut};

#[derive(Clone, Copy)]
struct Small(u32);
impl Small {
    fn as_usize(&self) -> usize { self.0 as usize }
}
#[derive(Clone, Copy)]
struct Id(Small);
impl Id {
    fn as_usize(&self) -> usize { self.0.as_usize() }
}

impl<T> Index<Id> for [T] {
    type Output = T;
    fn index(&self, index: Id) -> &T { &self[index.as_usize()] }
}
impl<T> IndexMut<Id> for [T] {
    fn index_mut(&mut self, index: Id) -> &mut T { &mut self[index.as_usize()] }
}
impl<T> Index<Id> for Vec<T> {
    type Output = T;
    fn index(&self, index: Id) -> &T { &self[index.as_usize()] }
}
impl<T> IndexMut<Id> for Vec<T> {
    fn index_mut(&mut self, index: Id) -> &mut T { &mut self[index.as_usize()] }
}

struct Pool { names: Vec<String>, counts: Vec<u64> }

impl Pool {
    fn bump(&mut self, id: Id) {
        self.counts[id] += 1;
        self.names[id].push('!');
    }
}

struct Held { items: Vec<u64> }
impl AsMut<Vec<u64>> for Held {
    fn as_mut(&mut self) -> &mut Vec<u64> { &mut self.items }
}

fn set(s: &mut [u64], id: Id) { s[id] = 40; }

fn id(n: u32) -> Id { Id(Small(n)) }

fn main() {
    let mut p = Pool { names: vec!["a".to_string(), "b".to_string()], counts: vec![0, 0, 0] };
    p.bump(id(1));
    p.bump(Id(Small(1)));
    set(&mut p.counts, id(2));
    p.counts[Id(Small(0))] = p.counts[id(1)] + 7;
    println!("{} {} {:?}", p.names[id(0)], p.names[id(1)], p.counts);
    let mut h = Held { items: vec![1] };
    h.as_mut().push(2);
    h.as_mut()[0] += 4;
    println!("{:?}", h.items);
}
