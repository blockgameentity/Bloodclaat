// An `impl` a function body declares is found after the others, and the copies of a generic `impl`
// after it: each still has its place among those that share a method's name.
trait Named {
    fn name(&self) -> u32;
}

trait Summed {
    fn total(&self) -> u32;
}

trait Scored {
    fn total(&self) -> u32;
}

trait Value {
    fn value(&self) -> u32;
}

impl Value for u8 {
    fn value(&self) -> u32 {
        u32::from(*self)
    }
}

struct Pair<T> {
    first: T,
    second: T,
}

impl<T: Value> Summed for Pair<T> {
    fn total(&self) -> u32 {
        self.first.value() + self.second.value()
    }
}

impl<T: Value> Scored for Pair<T> {
    fn total(&self) -> u32 {
        10 * self.first.value() + self.second.value()
    }
}

fn summed<S: Summed>(s: &S) -> u32 {
    s.total()
}

fn scored<S: Scored>(s: &S) -> u32 {
    s.total()
}

fn local() -> u32 {
    struct Local {
        n: u32,
    }
    impl Named for Local {
        fn name(&self) -> u32 {
            self.n
        }
    }
    Local { n: 4 }.name()
}

fn main() {
    let pair: Pair<u8> = Pair { first: 1, second: 2 };
    println!("{} {} {}", local(), summed(&pair), scored(&pair));
}
