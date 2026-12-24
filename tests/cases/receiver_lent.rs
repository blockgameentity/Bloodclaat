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

struct Walk<'a, A: Store> {
    store: &'a A,
    at: usize,
}

impl<'a, A: Store> Iterator for Walk<'a, A> {
    type Item = A::Item;
    fn next(&mut self) -> Option<A::Item> {
        let found = self.store.get(self.at);
        self.at += 1;
        found
    }
}

struct Bag<A: Store>(A);

impl<'a, A: Store> IntoIterator for &'a Bag<A> {
    type Item = A::Item;
    type IntoIter = Walk<'a, A>;
    fn into_iter(self) -> Walk<'a, A> {
        Walk { store: &self.0, at: 0 }
    }
}

struct Guard<'a, A: Store> {
    held: &'a u32,
    _store: std::marker::PhantomData<A>,
}

impl<'a, A: Store> std::ops::Deref for Guard<'a, A> {
    type Target = u32;
    fn deref(&self) -> &u32 {
        self.held
    }
}

fn main() {
    let bag = Bag(Words(vec![3, 1, 4]));
    for word in &bag {
        println!("{word}");
    }
    let n = 7u32;
    let guard: Guard<Words> = Guard { held: &n, _store: std::marker::PhantomData };
    println!("{}", *guard + 1);
}
