// A type that iterates both by value and by reference: `self.into_iter()` in a method on `&self`
// is the reference's, as in tracing-subscriber's `Targets::iter`.
struct Bag {
    items: Vec<String>,
}

struct Names<'a> {
    items: &'a [String],
    at: usize,
}

impl<'a> Iterator for Names<'a> {
    type Item = &'a String;
    fn next(&mut self) -> Option<&'a String> {
        if self.at == self.items.len() {
            return None;
        }
        let found = &self.items[self.at];
        self.at += 1;
        Some(found)
    }
}

struct Taken {
    items: Vec<String>,
}

impl Iterator for Taken {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        self.items.pop()
    }
}

impl IntoIterator for Bag {
    type Item = String;
    type IntoIter = Taken;
    fn into_iter(self) -> Taken {
        Taken { items: self.items }
    }
}

impl<'a> IntoIterator for &'a Bag {
    type Item = &'a String;
    type IntoIter = Names<'a>;
    fn into_iter(self) -> Names<'a> {
        Names { items: &self.items, at: 0 }
    }
}

impl Bag {
    fn iter(&self) -> Names<'_> {
        self.into_iter()
    }
}

fn main() {
    let bag = Bag { items: vec![String::from("a"), String::from("b")] };
    for s in bag.iter() {
        println!("{s}");
    }
    for s in &bag {
        println!("{s}");
    }
    for s in bag {
        println!("{s}");
    }
}
