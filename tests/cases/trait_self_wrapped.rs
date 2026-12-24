// A method that takes `self` by value into what it answers, as winnow's `Parser::void`, where the
// implementer is generic over what it holds: that may be a view, which goes along with the answer.
trait Shown: Sized {
    fn show(&self) -> u32;

    fn twice(self) -> Twice<Self> {
        Twice { inner: self }
    }
}

struct Twice<T> {
    inner: T,
}

impl<T: Shown> Twice<T> {
    fn show(&self) -> u32 {
        self.inner.show() * 2
    }
}

struct Held<V> {
    value: V,
    count: u32,
}

impl<V: Clone> Shown for Held<V> {
    fn show(&self) -> u32 {
        self.count
    }
}

impl Shown for u32 {
    fn show(&self) -> u32 {
        *self
    }
}

fn wrapped(held: Held<&str>) -> u32 {
    held.twice().show()
}

fn main() {
    println!("{}", 4u32.twice().show());
    println!("{}", wrapped(Held { value: "x", count: 7 }));
}
