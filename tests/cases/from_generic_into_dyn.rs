// An `impl<S: Trait> From<S>` that keeps what it is given as a `dyn`, reached by `into` and by `from`.
trait Show {
    fn show(&self) -> String;
}

struct Word {
    text: &'static str,
}

impl Show for Word {
    fn show(&self) -> String {
        self.text.to_string()
    }
}

struct Wrap<T> {
    inner: T,
}

impl<T: Show> Show for Wrap<T> {
    fn show(&self) -> String {
        format!("({})", self.inner.show())
    }
}

struct Holder {
    held: Box<dyn Show>,
}

impl<S: Show + 'static> From<S> for Holder {
    fn from(shown: S) -> Self {
        Holder { held: Box::new(shown) }
    }
}

fn hold<T: Show + 'static>(shown: T) -> Holder {
    shown.into()
}

fn main() {
    let a: Holder = Word { text: "a" }.into();
    let b = Holder::from(Wrap { inner: Word { text: "b" } });
    let c = hold(Wrap { inner: Wrap { inner: Word { text: "c" } } });
    for holder in [a, b, c] {
        println!("{}", holder.held.show());
    }
}
