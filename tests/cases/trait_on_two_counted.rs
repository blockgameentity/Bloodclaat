//! One trait of the program on `Arc`s of two of its types, a method of each calling another of it.

use std::sync::Arc;

trait Unlist {
    fn unlist(&self) -> bool;
    fn owners(&self) -> usize {
        0
    }
    fn unlist_among(&self, _retired: usize) -> bool {
        self.unlist()
    }
}

struct Buf {
    size: u32,
}

struct Chunk {
    pages: u32,
}

impl Drop for Buf {
    fn drop(&mut self) {
        println!("drop buf {}", self.size);
    }
}

impl Drop for Chunk {
    fn drop(&mut self) {
        println!("drop chunk {}", self.pages);
    }
}

impl Unlist for Arc<Buf> {
    fn unlist(&self) -> bool {
        self.unlist_among(1)
    }
    fn owners(&self) -> usize {
        Arc::strong_count(self)
    }
    fn unlist_among(&self, retired: usize) -> bool {
        if Arc::strong_count(self) != retired {
            return false;
        }
        println!("buf of {} unlisted", self.size);
        true
    }
}

impl Unlist for Arc<Chunk> {
    fn unlist(&self) -> bool {
        self.unlist_among(1)
    }
    fn owners(&self) -> usize {
        Arc::strong_count(self)
    }
    fn unlist_among(&self, retired: usize) -> bool {
        if Arc::strong_count(self) != retired {
            return false;
        }
        println!("chunk of {} unlisted", self.pages);
        true
    }
}

fn asked<T: Unlist>(t: &T) -> bool {
    t.unlist_among(1)
}

fn main() {
    let buf = Arc::new(Buf { size: 64 });
    let chunk = Arc::new(Chunk { pages: 3 });
    let shared = chunk.clone();
    println!("{} {}", buf.unlist(), chunk.unlist());
    println!("{} {}", buf.owners(), shared.owners());
    println!("{}", shared.unlist_among(2));
    println!("{} {}", asked(&buf), asked(&chunk));
}
