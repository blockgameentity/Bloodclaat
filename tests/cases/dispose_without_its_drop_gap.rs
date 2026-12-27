//@ gap: Queue.drop
//@ gap: Turn.drop
// A `Drop` that has no translation, of a type over a parameter and of a plain one, as those of futures-util's ready to
// run queue: what ends such a value says so and stops, where it called a function that is not there.
use std::sync::Barrier;

struct Queue<T> {
    of: Vec<T>,
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        Barrier::new(1).wait();
        self.of.clear();
    }
}

struct Turn {
    number: u32,
}

impl Drop for Turn {
    fn drop(&mut self) {
        Barrier::new(self.number as usize).wait();
    }
}

fn ended(of: Vec<u8>) -> usize {
    let q = Queue { of };
    let t = Turn { number: 1 };
    q.of.len() + t.number as usize
}

pub fn run() -> String {
    format!("{}", ended(vec![1, 2]))
}
