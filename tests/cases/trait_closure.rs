//! A closure in the implementation of a trait method that takes its value and answers with a
//! generic type, as `Iterator::count` does through `fold`.
struct Numbers {
    left: Vec<u32>,
    name: String,
}

trait Tally<E> {
    fn folded<B>(self, init: B, f: impl Fn(B, u32) -> Result<B, E>) -> Result<B, E>;

    fn tally(self) -> Result<u64, E>
    where
        Self: Sized,
    {
        self.folded(0u64, |n, _| Ok(n + 1))
    }

    fn total(self) -> Result<u64, E>
    where
        Self: Sized,
    {
        self.folded(0u64, |n, x| Ok(n + u64::from(x)))
    }
}

impl Tally<String> for Numbers {
    fn folded<B>(self, init: B, f: impl Fn(B, u32) -> Result<B, String>) -> Result<B, String> {
        let mut acc = init;
        for x in &self.left {
            if *x > 100 {
                return Err(self.name.clone());
            }
            acc = f(acc, *x)?;
        }
        Ok(acc)
    }
}

fn numbers(last: u32) -> Numbers {
    Numbers { left: vec![3, 4, last], name: "numbers".to_string() }
}

fn main() {
    println!("{:?}", numbers(5).tally());
    println!("{:?}", numbers(5).total());
    println!("{:?}", numbers(500).tally());
}
