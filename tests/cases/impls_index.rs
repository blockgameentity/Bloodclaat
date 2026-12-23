//! `Index` and `AsRef` written by hand.
use std::ops::{Index, Range};

struct Grid {
    cells: Vec<u32>,
    width: usize,
}

impl Index<(usize, usize)> for Grid {
    type Output = u32;
    fn index(&self, at: (usize, usize)) -> &u32 {
        &self.cells[at.1 * self.width + at.0]
    }
}

struct Names(Vec<String>);

impl Index<usize> for Names {
    type Output = String;
    fn index(&self, i: usize) -> &String {
        &self.0[i]
    }
}

impl Index<Range<usize>> for Names {
    type Output = [String];
    fn index(&self, r: Range<usize>) -> &[String] {
        &self.0[r]
    }
}

struct Word {
    text: String,
}

impl AsRef<str> for Word {
    fn as_ref(&self) -> &str {
        &self.text
    }
}

fn main() {
    let g = Grid { cells: vec![1, 2, 3, 4], width: 2 };
    println!("{} {}", g[(1, 0)], g[(0, 1)] + 10);
    let n = Names(vec!["a".to_string(), "bb".to_string(), "ccc".to_string()]);
    println!("{} {}", n[1], n[2].len());
    for s in &n[0..2] {
        println!("{s}");
    }
    let w = Word { text: "hi".to_string() };
    println!("{}", w.as_ref());
}
