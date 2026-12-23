struct Cell<T> {
    n: Option<T>,
}

impl<T: Clone> Cell<T> {
    fn try_get<F: FnOnce() -> Result<T, E>, E>(&self, f: F) -> Result<T, E> {
        match &self.n {
            Some(v) => Ok(v.clone()),
            None => f(),
        }
    }

    fn get<F: FnOnce() -> T>(&self, f: F) -> T {
        enum Void {}
        match self.try_get(|| Ok::<T, Void>(f())) {
            Ok(v) => v,
            Err(void) => match void {},
        }
    }
}

fn main() {
    let a: Cell<u64> = Cell { n: None };
    let b: Cell<String> = Cell { n: Some("s".to_string()) };
    println!("{} {}", a.get(|| 3), b.get(|| String::new()));
}
