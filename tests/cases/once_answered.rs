//! What a `OnceLock` holds, answered as a reference, is reported: Blood would be given a copy where
//! it asks for a view. A struct of a type parameter with one is copied per type.
//@ gap: a reference into a `OnceLock` answered by a function
use std::sync::OnceLock;

struct Slot<P> {
    arms: Vec<OnceLock<P>>,
}

impl<P: Clone> Slot<P> {
    fn new(arms: usize) -> Self {
        Self { arms: (0..arms).map(|_| OnceLock::new()).collect() }
    }

    fn pick(&self, arm: usize) -> Option<&P> {
        self.arms.get(arm)?.get()
    }

    fn fill(&self, i: usize, p: P) {
        let _ = self.arms[i].set(p);
    }

    fn filled(&self) -> usize {
        self.arms.iter().filter(|a| a.get().is_some()).count()
    }
}

pub fn run() -> String {
    let words: Slot<String> = Slot::new(2);
    let numbers: Slot<u32> = Slot::new(3);
    words.fill(0, "zero".to_string());
    numbers.fill(2, 2);
    format!("{} {} {:?}\n", words.filled(), numbers.filled(), words.pick(0))
}
