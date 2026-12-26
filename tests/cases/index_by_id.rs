#[derive(Clone, Copy)]
struct Id(u32);

impl Id {
    fn as_usize(&self) -> usize {
        self.0 as usize
    }
}

impl<T> std::ops::Index<Id> for Vec<T> {
    type Output = T;

    fn index(&self, index: Id) -> &T {
        &self[index.as_usize()]
    }
}

impl<T> std::ops::IndexMut<Id> for Vec<T> {
    fn index_mut(&mut self, index: Id) -> &mut T {
        &mut self[index.as_usize()]
    }
}

impl<T> std::ops::Index<Id> for [T] {
    type Output = T;

    fn index(&self, index: Id) -> &T {
        &self[index.as_usize()]
    }
}

struct Node {
    next: Vec<u32>,
}

fn total(of: &[u32], at: Id) -> u32 {
    of[at] * 2
}

fn main() {
    let mut nodes = vec![Node { next: vec![] }, Node { next: vec![1] }];
    let mut counts = vec![5u32, 7];
    let one = Id(1);
    counts[one] += 3;
    counts[Id(0)] = counts[one] + 1;
    nodes[Id(0)].next.push(9);
    println!("{counts:?} {} {}", total(&counts, one), nodes[one].next.len());
    println!("{:?}", nodes[Id(0)].next);
}
