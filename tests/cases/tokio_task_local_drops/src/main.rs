//! A `tokio::task_local!` whose value has a `Drop`: it goes when its scope ends, the inner one first.
tokio::task_local! {
    static HELD: Held;
}

struct Held(&'static str);

impl Drop for Held {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn held() -> &'static str {
    HELD.try_with(|h| h.0).unwrap_or("nothing")
}

async fn inner(n: i32) -> i32 {
    println!("in {} with {n}", held());
    let twice = HELD.scope(Held("inner"), async { println!("in {}", held()); n * 2 }).await;
    println!("back in {}", held());
    twice
}

#[tokio::main]
async fn main() {
    println!("in {}", held());
    let n = HELD.scope(Held("outer"), inner(4)).await;
    println!("{n}, in {}", held());
}
