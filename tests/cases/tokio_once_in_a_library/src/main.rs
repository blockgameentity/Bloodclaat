//! A closure of the program's given to a function of another crate that awaits what it answers, as the caches of an SDK take it.

use cache::{twice, Loaded, Taken};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

#[derive(Debug, Clone)]
struct Token {
    text: String,
}

#[derive(Debug)]
struct Refused(String);

struct Client {
    tries: AtomicU32,
    tokens: Loaded<Token>,
    region: Taken<String, Refused>,
}

impl Client {
    async fn fetch(&self, name: &str) -> Result<(Token, u32), Refused> {
        let n = self.tries.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(3)).await;
        if n == 0 { Err(Refused(format!("{name}: not yet"))) } else { Ok((Token { text: format!("{name}-{n}") }, n)) }
    }

    async fn token(&self) -> Result<Token, Refused> {
        self.tokens.get_or_load(|| async { self.fetch("token").await }).await
    }

    async fn region(&self) -> Result<String, Refused> {
        let found = self
            .region
            .get_or_init(
                {
                    let name = "north".to_string();
                    move || async move { if name.len() > 9 { Ok(name) } else { Err(Refused(name)) } }
                },
                Refused("told before".to_string()),
            )
            .await?;
        Ok(found.to_string())
    }
}

#[tokio::main]
async fn main() {
    let client = Client { tries: AtomicU32::new(0), tokens: Loaded::new(), region: Taken::new() };
    println!("{:?}", client.token().await);
    println!("{:?}", client.token().await.map(|t| t.text));
    println!("{:?} {}", client.token().await, client.tries.load(Ordering::SeqCst));
    println!("{:?}", client.region().await);
    println!("{:?}", client.region().await);
    let base = 10;
    println!("{}", twice(|n| async move { n * base }).await);
}
