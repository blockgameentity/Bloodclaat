//! A `timeout` round a request: straight round `send`, round an `async fn` that sends, and one that
//! is long enough. A request given up is hung up on.

use std::time::Duration;
use tokio::time::timeout;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

async fn fetch(client: reqwest::Client, url: String) -> String {
    let _held = Loud(1);
    match client.get(url).send().await {
        Ok(answer) => answer.text().await.unwrap_or_default(),
        Err(e) => format!("failed {}", e.is_timeout()),
    }
}

#[tokio::main]
async fn main() {
    let base = std::env::var("BASE").unwrap();
    let client = reqwest::Client::new();
    let short = Duration::from_millis(200);
    let long = Duration::from_secs(30);
    // The server serves both programs: what it counted before this one is not ours.
    let before: u32 = fetch(client.clone(), format!("{base}/closed")).await.parse().unwrap();

    let got = timeout(short, client.get(format!("{base}/never")).send()).await;
    println!("{}", got.is_ok());
    let got = timeout(short, fetch(client.clone(), format!("{base}/never"))).await;
    println!("{}", got.is_ok());
    let got = timeout(long, fetch(client.clone(), format!("{base}/one"))).await;
    match got {
        Ok(text) => println!("{text}"),
        Err(_) => println!("late"),
    }
    let got = timeout(long, client.get(format!("{base}/two")).send()).await;
    match got {
        Ok(Ok(answer)) => println!("{} {}", answer.status(), answer.text().await.unwrap()),
        _ => println!("late"),
    }
    // The server counts a hang-up as it sees it.
    let mut closed = 0;
    for _ in 0..100 {
        let total: u32 = fetch(client.clone(), format!("{base}/closed")).await.parse().unwrap();
        closed = total - before;
        if closed == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    println!("{closed}");
}
