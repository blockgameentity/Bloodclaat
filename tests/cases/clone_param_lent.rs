// A clone of a lent value of a parameter's type, kept where the trait says the answer borrows
// nothing, as tracing-subscriber's `Context::new`.
struct Kept<T> {
    value: Option<T>,
}

impl<T: Clone> Kept<T> {
    fn new(value: &T) -> Kept<T> {
        Kept { value: Some(value.clone()) }
    }
}

trait Make<T> {
    fn make(&self) -> Kept<T>;
}

struct Maker<T> {
    seed: T,
}

impl<T: Clone> Make<T> for Maker<T> {
    fn make(&self) -> Kept<T> {
        Kept::new(&self.seed)
    }
}

fn main() {
    let m = Maker { seed: String::from("seed") };
    let a = m.make();
    let b = Kept::new(&m.seed);
    println!("{} {} {}", a.value.unwrap_or_default(), b.value.unwrap_or_default(), m.seed);
}
