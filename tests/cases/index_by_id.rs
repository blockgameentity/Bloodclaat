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

struct Groups {
    ranges: Vec<(u32, u32)>,
    names: Vec<Vec<usize>>,
}

impl Groups {
    fn add<N: AsRef<str>>(&mut self, at: Id, name: Option<N>) {
        let end = &mut self.ranges[at].1;
        *end = *end + 2;
        if let Some(name) = name {
            self.names[at].push(name.as_ref().len());
        }
    }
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
    let mut groups = Groups { ranges: vec![(0, 1), (2, 3)], names: vec![vec![], vec![]] };
    groups.add(one, Some("a"));
    groups.add(Id(0), None::<&str>);
    groups.add(one, Some(String::from("b")));
    println!("{:?} {:?}", groups.ranges, groups.names);
}
