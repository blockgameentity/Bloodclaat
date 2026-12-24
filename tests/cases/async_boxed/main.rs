//! What `async_trait` makes of an `async fn` in a trait, written out: a method that answers a boxed
//! future, awaited where it is made, through a generic bound, a trait object and the type itself.

use std::future::Future;
use std::pin::Pin;

trait Store: Send + Sync {
    fn get<'a>(&'a self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + 'a>>;
    fn twice<'a>(&'a self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + 'a>> {
        Box::pin(async move { self.get(key).await * 2 })
    }
}

struct Plus(u32);

impl Store for Plus {
    fn get<'a>(&'a self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + 'a>> {
        Box::pin(async move { self.0 + key })
    }
}

async fn through<S: Store>(store: &S) -> u32 {
    store.get(1).await + store.twice(2).await
}

async fn all() {
    let plus = Plus(10);
    println!("{}", plus.get(1).await);
    println!("{}", through(&plus).await);
    let stores: Vec<Box<dyn Store>> = vec![Box::new(Plus(1)), Box::new(Plus(2))];
    for store in &stores {
        println!("{} {}", store.get(3).await, store.twice(3).await);
    }
}

fn main() {
    futures::executor::block_on(all());
}
