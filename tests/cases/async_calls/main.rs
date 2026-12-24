//! `async fn` and async blocks awaited where they are made, run by `block_on`.

struct Counter {
    total: u32,
}

impl Counter {
    async fn add(&mut self, n: u32) -> u32 {
        self.total += n;
        self.total
    }
}

async fn double(x: u32) -> u32 {
    x * 2
}

async fn parsed(text: &str) -> Result<u32, std::num::ParseIntError> {
    let n: u32 = text.parse()?;
    Ok(double(n).await)
}

async fn all() {
    let mut counter = Counter { total: 0 };
    counter.add(double(3).await).await;
    println!("{}", counter.add(1).await);
    let base = 10;
    println!("{}", async move { base + double(base).await }.await);
    println!("{:?} {}", parsed("21").await, parsed("no").await.is_err());
}

fn main() {
    futures::executor::block_on(all());
}
