// A field whose type is written as the iterator of a list: `<Vec<T> as IntoIterator>::IntoIter`,
// as serde's deserializers over buffered items declare it.

struct Owned {
    iter: <Vec<String> as IntoIterator>::IntoIter,
    taken: usize,
}

impl Owned {
    fn new(items: Vec<String>) -> Owned {
        Owned { iter: items.into_iter(), taken: 0 }
    }

    fn next(&mut self) -> Option<String> {
        let item = self.iter.next()?;
        self.taken += 1;
        Some(item)
    }
}

struct Borrowed<'a> {
    iter: <&'a [u64] as IntoIterator>::IntoIter,
    sum: u64,
}

impl<'a> Borrowed<'a> {
    fn new(items: &'a [u64]) -> Borrowed<'a> {
        Borrowed { iter: items.into_iter(), sum: 0 }
    }

    fn step(&mut self) -> bool {
        match self.iter.next() {
            Some(n) => {
                self.sum = self.sum * 10 + *n;
                true
            }
            None => false,
        }
    }
}

fn main() {
    let mut owned = Owned::new(vec!["a".to_string(), "b".to_string()]);
    while let Some(item) = owned.next() {
        println!("{} {}", item, owned.taken);
    }
    let numbers = vec![3, 1, 4];
    let mut borrowed = Borrowed::new(&numbers);
    while borrowed.step() {}
    println!("{} {}", borrowed.sum, numbers.len());
}
