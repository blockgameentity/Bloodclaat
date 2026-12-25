//! The same shape as a `Drop` that only unnests a tree, with something in it that can be seen:
//! each of these keeps its `Drop`.

use std::sync::atomic::{AtomicUsize, Ordering};

static DROPPED: AtomicUsize = AtomicUsize::new(0);

struct Says(Vec<Says>, u32);

impl Drop for Says {
    fn drop(&mut self) {
        println!("says {}", self.1);
        let mut stack = std::mem::take(&mut self.0);
        while let Some(mut s) = stack.pop() {
            stack.extend(s.0.drain(..));
        }
    }
}

struct Counts(Vec<Counts>);

impl Drop for Counts {
    fn drop(&mut self) {
        DROPPED.fetch_add(1, Ordering::SeqCst);
        let mut stack = std::mem::take(&mut self.0);
        while let Some(mut s) = stack.pop() {
            stack.extend(s.0.drain(..));
        }
    }
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("noisy {}", self.0);
    }
}

struct Carries(Vec<Carries>, Noisy);

impl Drop for Carries {
    fn drop(&mut self) {
        let mut stack = std::mem::take(&mut self.0);
        while let Some(mut s) = stack.pop() {
            stack.extend(s.0.drain(..));
        }
    }
}

fn shout(m: Mapped) -> Mapped {
    println!("moved {}", m.1);
    m
}

struct Mapped(Vec<Mapped>, u32);

impl Drop for Mapped {
    fn drop(&mut self) {
        let mut stack = std::mem::take(&mut self.0);
        while let Some(mut s) = stack.pop() {
            stack.extend(s.0.drain(..).map(shout));
        }
    }
}

fn main() {
    {
        let _a = Says(vec![Says(vec![], 2)], 1);
    }
    println!("counted {}", DROPPED.load(Ordering::SeqCst));
    {
        let _b = Counts(vec![Counts(vec![])]);
    }
    println!("counted {}", DROPPED.load(Ordering::SeqCst));
    {
        let _c = Carries(vec![Carries(vec![], Noisy(2)), Carries(vec![], Noisy(3))], Noisy(1));
    }
    {
        let _e = Mapped(vec![Mapped(vec![Mapped(vec![], 3)], 2)], 1);
    }
}
