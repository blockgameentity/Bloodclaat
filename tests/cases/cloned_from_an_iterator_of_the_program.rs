// Items of a generic type that an iterator of the program lends, cloned and collected.
struct Bag<T> {
    items: Vec<T>,
}

struct Lent<'a, T> {
    bag: &'a Bag<T>,
    at: usize,
}

impl<'a, T> Iterator for Lent<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let item = self.bag.items.get(self.at)?;
        self.at += 1;
        Some(item)
    }
}

impl<T: Clone> Bag<T> {
    fn lent(&self) -> Lent<'_, T> {
        Lent { bag: self, at: 0 }
    }

    fn copied_twice(&self) -> Vec<T> {
        let mut all: Vec<T> = self.lent().cloned().collect();
        all.extend(self.lent().cloned());
        all
    }
}

fn main() {
    let bag = Bag { items: vec!["a".to_string(), "b".to_string()] };
    println!("{}", bag.copied_twice().join(","));
}
