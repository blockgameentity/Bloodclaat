//! A shared value given to generic code that ends it ends once, with its last owner.
use std::sync::Arc;

struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn end<T>(x: T) {
    println!("ending");
    drop(x);
    println!("ended");
}

fn through<T: Clone>(x: &T) {
    let mine = x.clone();
    println!("holding");
    end(mine);
}

fn keep<T>(out: &mut Vec<T>, x: T) -> usize {
    out.push(x);
    out.len()
}

pub fn run() -> String {
    let a = Arc::new(Loud { id: 1 });
    end(a.clone());
    println!("count {}", Arc::strong_count(&a));
    through(&a);
    println!("count {}", Arc::strong_count(&a));
    let mut held = Vec::new();
    let n = keep(&mut held, a.clone());
    end(a);
    println!("held {}", held[0].id);
    end(held);
    println!("end");
    format!("{n}\n")
}
