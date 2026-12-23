struct Cell {
    n: u64,
}


impl Cell {
    fn try_get<F: FnOnce() -> Result<u64, E>, E>(&self, f: F) -> Result<u64, E> {
        if self.n != 0 {
            Ok(self.n)
        } else {
            f()
        }
    }

    fn get<F: FnOnce() -> u64>(&self, f: F) -> u64 {
        enum Void {}
        match self.try_get(|| Ok::<u64, Void>(f())) {
            Ok(v) => v,
            Err(void) => match void {},
        }
    }
}

fn main() {
    let a = Cell { n: 0 };
    let b = Cell { n: 7 };
    println!("{} {}", a.get(|| 3), b.get(|| 3));
}
