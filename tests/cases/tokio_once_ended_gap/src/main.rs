//@ gap: a wait under a `timeout` for an async cell being filled
//! A `OnceCell` whose first asker is ended by a `timeout` while it fills the cell: the next one starts anew.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::sync::OnceCell;
use tokio::time::{sleep, timeout};

struct Source {
    cell: OnceCell<u32>,
    tries: AtomicU32,
}

impl Source {
    async fn number(&self) -> u32 {
        *self
            .cell
            .get_or_init(|| async {
                let n = self.tries.fetch_add(1, Ordering::SeqCst);
                sleep(Duration::from_millis(if n == 0 { 2000 } else { 1 })).await;
                n
            })
            .await
    }
}

#[tokio::main]
async fn main() {
    let source = Source { cell: OnceCell::new(), tries: AtomicU32::new(0) };
    println!("{}", timeout(Duration::from_millis(30), source.number()).await.is_err());
    println!("{:?}", source.cell.get());
    println!("{} {}", source.number().await, source.tries.load(Ordering::SeqCst));
}
