// A clone of a field of a parameter's type, handed to a constructor in an impl whose trait says
// the answer borrows nothing, as tracing-subscriber's `Delimited::make_visitor`.
trait Make<T> {
    type Out;
    fn make(&self, t: T) -> Self::Out;
}

struct Base;

impl Make<u32> for Base {
    type Out = u32;
    fn make(&self, t: u32) -> u32 {
        t + 1
    }
}

struct Delimited<D, V> {
    delimiter: D,
    inner: V,
}

struct Out<D, V> {
    delimiter: D,
    seen: bool,
    inner: V,
}

impl<D, V> Out<D, V> {
    fn new(delimiter: D, inner: V) -> Self {
        Self { delimiter, inner, seen: false }
    }
}

impl<D, V, T> Make<T> for Delimited<D, V>
where
    D: AsRef<str> + Clone,
    V: Make<T>,
{
    type Out = Out<D, V::Out>;
    fn make(&self, t: T) -> Self::Out {
        let inner = self.inner.make(t);
        Out::new(self.delimiter.clone(), inner)
    }
}

fn main() {
    let d = Delimited { delimiter: String::from(", "), inner: Base };
    let first = d.make(4);
    let second = d.make(8);
    println!("{}{}{}", first.delimiter, first.inner, first.seen);
    println!("{}{}{}", second.delimiter, second.inner, d.delimiter);
}
