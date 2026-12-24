trait Store {
    type Item: Copy + std::fmt::Display;
    fn get(&self, at: usize) -> Option<Self::Item>;
}

struct Words(Vec<u32>);

impl Store for Words {
    type Item = u32;
    fn get(&self, at: usize) -> Option<u32> {
        self.0.get(at).copied()
    }
}

// `A::Item` is a parameter of its own in Blood, which no receiver settles.
struct Walk<A: Store> {
    store: A,
    at: usize,
}

impl<A: Store> Iterator for Walk<A> {
    type Item = A::Item;
    fn next(&mut self) -> Option<A::Item> {
        let found = self.store.get(self.at);
        self.at += 1;
        found
    }
}

struct Bag<A: Store>(Option<A>);

impl<A: Store> IntoIterator for Bag<A> {
    type Item = A::Item;
    type IntoIter = Walk<A>;
    fn into_iter(self) -> Walk<A> {
        Walk { store: self.0.unwrap(), at: 0 }
    }
}

fn main() {
    let words: Vec<u32> = vec![3, 1, 4];
    let mut walk = Bag(Some(Words(words))).into_iter();
    if let Some(first) = walk.next() {
        println!("first {first}");
    }
    for word in walk {
        println!("{word}");
    }
    let more: Vec<u32> = vec![1, 5];
    for word in Bag(Some(Words(more))) {
        println!("{word}");
    }
}
