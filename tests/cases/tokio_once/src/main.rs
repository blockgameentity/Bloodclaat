//! `tokio::sync::OnceCell`: filled once by what a closure's future answers, while the others wait; one that fails leaves it empty.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::sync::OnceCell;

static MADE: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Clone, PartialEq)]
struct Provider {
    name: String,
    number: u32,
}

impl Provider {
    async fn make(name: String) -> Provider {
        tokio::time::sleep(Duration::from_millis(20)).await;
        Provider { name, number: MADE.fetch_add(1, Ordering::SeqCst) }
    }
}

struct Source {
    inner: OnceCell<Provider>,
    name: String,
}

impl Source {
    async fn provider(&self) -> &Provider {
        self.inner.get_or_init(|| Provider::make(self.name.clone())).await
    }
}

#[derive(Default)]
struct Profile {
    parsed: Arc<OnceCell<Result<Vec<String>, String>>>,
    text: String,
}

impl Profile {
    async fn parsed(&self) -> Result<Vec<String>, String> {
        let parsed = self
            .parsed
            .get_or_init(|| async {
                tokio::task::yield_now().await;
                if self.text.is_empty() {
                    return Err("nothing to read".to_string());
                }
                Ok(self.text.split(' ').map(String::from).collect())
            })
            .await;
        parsed.clone()
    }
}

async fn read(tries: &AtomicU32, good: bool) -> Result<u64, String> {
    let n = tries.fetch_add(1, Ordering::SeqCst);
    if good { Ok(n as u64 + 40) } else { Err(format!("try {n}")) }
}

#[tokio::main]
async fn main() {
    let source = Arc::new(Source { inner: OnceCell::new(), name: "ecs".into() });
    println!("{}", source.inner.get().is_none());
    let mut tasks = Vec::new();
    for _ in 0..4 {
        let source = source.clone();
        tasks.push(tokio::spawn(async move { source.provider().await.clone() }));
    }
    for t in tasks {
        println!("{:?}", t.await.unwrap());
    }
    println!("{:?} {}", source.inner.get(), MADE.load(Ordering::SeqCst));

    let full = Profile { text: "a bc".into(), ..Default::default() };
    println!("{:?} {:?}", full.parsed().await, full.parsed().await);
    println!("{:?} {:?}", Profile::default().parsed().await, full.parsed.get().map(|r| r.is_ok()));

    let tries = AtomicU32::new(0);
    let cell = OnceCell::new();
    println!("{:?}", cell.get_or_try_init(|| read(&tries, false)).await);
    println!("{:?}", cell.get());
    println!("{:?}", cell.get_or_try_init(|| async { read(&tries, true).await.map(|n| n + 1) }).await);
    println!("{:?}", cell.get_or_try_init(|| read(&tries, false)).await);
    println!("{:?} {}", cell.get(), tries.load(Ordering::SeqCst));
}
