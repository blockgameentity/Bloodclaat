// `moka::future::Cache` as a web service uses it: a shared, bounded map whose entries expire.
use moka::future::Cache;
use std::time::Duration;

#[derive(Clone)]
struct State {
    names: Cache<(u32, u32), String>,
    count: Cache<String, u64>,
}

async fn look(state: &State, key: (u32, u32)) -> String {
    match state.names.get(&key).await {
        Some(name) => name,
        None => "-".to_string(),
    }
}

#[tokio::main]
async fn main() {
    let state = State {
        names: Cache::builder().max_capacity(100).time_to_live(Duration::from_millis(1500)).build(),
        count: Cache::new(10),
    };
    let other = state.clone();

    state.names.insert((1, 2), "one".to_string()).await;
    println!("{} {}", look(&other, (1, 2)).await, look(&state, (2, 1)).await);

    other.names.insert((1, 2), "again".to_string()).await;
    println!("{}", look(&state, (1, 2)).await);

    state.names.invalidate(&(1, 2)).await;
    println!("{}", look(&other, (1, 2)).await);

    state.names.insert((3, 3), "old".to_string()).await;
    tokio::time::sleep(Duration::from_millis(1000)).await;
    state.names.insert((4, 4), "new".to_string()).await;
    println!("{} {}", look(&state, (3, 3)).await, look(&state, (4, 4)).await);
    tokio::time::sleep(Duration::from_millis(1000)).await;
    println!("{} {}", look(&state, (3, 3)).await, look(&state, (4, 4)).await);

    for n in 0..30u64 {
        state.count.insert(format!("k{}", n), n).await;
        state.count.run_pending_tasks().await;
    }
    println!("{}", state.count.entry_count() <= 10);
    let small: Cache<String, u64> = Cache::new(5);
    small.insert("a".to_string(), 1).await;
    small.insert("b".to_string(), 2).await;
    small.invalidate("a").await;
    small.run_pending_tasks().await;
    println!("{} {:?} {:?}", small.entry_count(), small.get("a").await, small.get("b").await);
}
