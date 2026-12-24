use std::ops::{Index, IndexMut};

struct Grid {
    cells: Vec<u32>,
    wide: usize,
}

impl Index<(usize, usize)> for Grid {
    type Output = u32;
    fn index(&self, at: (usize, usize)) -> &u32 {
        &self.cells[at.1 * self.wide + at.0]
    }
}

impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, at: (usize, usize)) -> &mut u32 {
        &mut self.cells[at.1 * self.wide + at.0]
    }
}

struct Stack<T> {
    items: Vec<T>,
}

impl<T> Index<usize> for Stack<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        &self.items[i]
    }
}

impl<T> IndexMut<usize> for Stack<T> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.items[i]
    }
}

struct Named {
    name: String,
}

impl AsMut<String> for Named {
    fn as_mut(&mut self) -> &mut String {
        &mut self.name
    }
}

fn main() {
    let mut g = Grid {
        cells: vec![0; 6],
        wide: 3,
    };
    g[(1, 1)] = 5;
    g[(2, 0)] += 2;
    let at = (1, 1);
    g[at] += g[(2, 0)];
    println!("{:?} {}", g.cells, g[at]);
    let mut s = Stack {
        items: vec![String::from("a")],
    };
    s[0].push('!');
    println!("{}", s[0]);
    let mut n = Named {
        name: String::from("n"),
    };
    n.as_mut().push('?');
    let held: &mut String = n.as_mut();
    held.push('.');
    println!("{}", n.name);
}
