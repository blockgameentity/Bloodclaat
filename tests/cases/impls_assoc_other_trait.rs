//! A wrapper whose associated type is one of the same name in another trait: `I::Item` is
//! that of `Source`, not once more that of `Relay`.
trait Source {
    type Item;
    fn take(&mut self) -> Self::Item;
}

trait Relay {
    type Item;
    fn relay(&mut self) -> Option<Self::Item>;
}

struct Wrap<I> {
    source: I,
}

impl<I: Source> Relay for Wrap<I> {
    type Item = I::Item;
    fn relay(&mut self) -> Option<I::Item> {
        Some(self.source.take())
    }
}

struct Count {
    at: u32,
}

impl Source for Count {
    type Item = u32;
    fn take(&mut self) -> u32 {
        self.at += 1;
        self.at
    }
}

fn twice<R: Relay>(r: &mut R) -> Vec<R::Item> {
    let mut out = Vec::new();
    for _ in 0..2 {
        if let Some(x) = r.relay() {
            out.push(x);
        }
    }
    out
}

fn main() {
    let mut c = Wrap { source: Count { at: 4 } };
    println!("{:?}", twice(&mut c));
}
