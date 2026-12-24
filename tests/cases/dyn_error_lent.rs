//! A `&dyn Error` that a call answers, a view through a generic method, handed to an owner.
use std::error::Error;

struct Held {
    inner: Box<dyn Error>,
}

struct Ref<T> {
    at: T,
}

impl Ref<Box<dyn Error>> {
    fn peek(self) -> Box<dyn Error> {
        self.at
    }
}

fn make(n: u32) -> Ref<Held> {
    Ref { at: Held { inner: format!("n{n}").into() } }
}

impl<T> Ref<T> {
    fn get(&self) -> &T {
        &self.at
    }
}

impl Held {
    fn error(this: Ref<Held>) -> String {
        Held::cause(&this).to_string()
    }
    fn cause(this: &Ref<Held>) -> &(dyn Error + 'static) {
        this.get().inner.as_ref()
    }
}

fn keep(r: &Ref<Box<dyn Error>>) -> &dyn Error {
    r.get().as_ref()
}

fn main() {
    println!("{}", Held::error(make(3)));
    let r: Ref<Box<dyn Error>> = Ref { at: "boxed".into() };
    println!("{}", keep(&r));
    println!("{}", r.peek());
}
