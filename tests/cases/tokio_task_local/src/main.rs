//! `tokio::task_local!`: a value for as long as a future runs, seen by all that it calls.
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

tokio::task_local! {
    static REQUEST: Arc<str>;
    pub static DEPTH: u32;
}

async fn with_request<F: Future>(id: Arc<str>, future: F) -> F::Output {
    REQUEST.scope(id, future).await
}

fn current() -> String {
    REQUEST.try_with(|id| id.to_string()).unwrap_or_default()
}

fn depth() -> i64 {
    match DEPTH.try_with(|d| *d) {
        Ok(d) => i64::from(d),
        Err(_) => -1,
    }
}

async fn answer(n: usize) -> Result<String, String> {
    tokio::time::sleep(Duration::from_millis(1)).await;
    if n == 0 {
        return Err(format!("refused, {}", current()));
    }
    Ok(format!("{} of {n}", current()))
}

async fn deeper() -> i64 {
    let before = depth();
    let inside = DEPTH.scope(7, async { depth() * 10 }).await;
    before + inside + depth()
}

#[tokio::main]
async fn main() {
    println!("outside: {:?} {}", current(), depth());

    let id: Arc<str> = Arc::from("abc-123");
    println!("{:?}", with_request(id.clone(), answer(2)).await);
    println!("{:?}", with_request(id.clone(), answer(0)).await);
    println!("after: {:?}, id still {id}", current());

    println!("{}", DEPTH.scope(1, deeper()).await);
    println!("after: {}", depth());

    // One that leaves early leaves the scope too.
    let early = REQUEST
        .scope(Arc::from("early"), async {
            let text = answer(0).await?;
            Ok::<_, String>(text.len())
        })
        .await;
    println!("{early:?} {:?}", current());

    // The futures of a `join!` are the same task; a spawned one is another.
    REQUEST
        .scope(Arc::from("both"), async {
            let (a, b) = tokio::join!(answer(1), answer(3));
            println!("{a:?} {b:?}");
            let other = tokio::spawn(answer(4)).await;
            println!("{:?}", other.unwrap());
            println!("{} {}", REQUEST.with(|id| id.len()), REQUEST.get());
        })
        .await;

    // Two tasks at a time each have their own.
    let mut tasks = Vec::new();
    for n in 1..4_usize {
        tasks.push(tokio::spawn(async move { DEPTH.scope(n as u32, deeper()).await }));
    }
    for t in tasks {
        println!("{}", t.await.unwrap());
    }
}
