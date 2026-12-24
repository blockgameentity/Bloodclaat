struct Inner { n: u32, name: String }

enum Outer {
    Has(Inner),
    Empty,
}

trait Cast {
    fn inner(&self) -> Option<&Inner> {
        None
    }
}

impl Cast for Outer {
    fn inner(&self) -> Option<&Inner> {
        match self {
            Outer::Has(i) => Some(i),
            Outer::Empty => None,
        }
    }
}

impl Cast for Inner {
    fn inner(&self) -> Option<&Inner> {
        Some(self)
    }
}

impl Cast for u32 {}

fn show<C: Cast>(c: &C) {
    match c.inner() {
        Some(i) => println!("{} {}", i.n, i.name),
        None => println!("none"),
    }
}

fn main() {
    show(&Outer::Has(Inner { n: 1, name: "a".to_string() }));
    show(&Outer::Empty);
    show(&Inner { n: 2, name: "b".to_string() });
    show(&7u32);
}
