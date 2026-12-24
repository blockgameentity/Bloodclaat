// What a trait's default method needs, the functions and defaults that call it need too: each is
// copied per type where the default puts the value in a `dyn`.
trait Show {
    fn show(&self) -> String;
}

struct Holder {
    shown: Box<dyn Show>,
}

struct Named<T> {
    inner: T,
}

impl Show for u64 {
    fn show(&self) -> String {
        format!("number {self}")
    }
}

impl Show for bool {
    fn show(&self) -> String {
        format!("flag {self}")
    }
}

impl<T: Show> Show for Named<T> {
    fn show(&self) -> String {
        format!("named {}", self.inner.show())
    }
}

impl<T: Show + 'static> From<Named<T>> for Holder {
    fn from(named: Named<T>) -> Holder {
        Holder { shown: Box::new(named) }
    }
}

trait Install: Sized
where
    Self: Into<Holder>,
{
    fn install(self) -> Holder {
        self.into()
    }

    fn twice(self) -> String {
        let held = self.install();
        format!("{}, {}", held.shown.show(), held.shown.show())
    }
}

impl<T> Install for T where T: Into<Holder> {}

struct Builder<T> {
    value: T,
}

impl<T: Show + 'static> Builder<T> {
    fn finish(self) -> Named<T> {
        Named { inner: self.value }
    }

    fn init(self) -> Holder {
        self.finish().install()
    }

    fn report(self) -> String {
        self.finish().twice()
    }
}

fn main() {
    println!("{}", Builder { value: 3u64 }.init().shown.show());
    println!("{}", Builder { value: true }.init().shown.show());
    println!("{}", Builder { value: 4u64 }.report());
}
