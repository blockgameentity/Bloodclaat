//! A runtime made by hand, and what is blocked on in it.

use std::time::Duration;

async fn double(x: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(1)).await;
    x * 2
}

fn quick() -> std::io::Result<u32> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    Ok(runtime.block_on(double(21)))
}

fn main() {
    println!("{}", quick().unwrap());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let offset = 5;
    let got = runtime.block_on(async {
        let task = tokio::spawn(double(offset));
        task.await.unwrap() + double(1).await
    });
    println!("{got}");
    match tokio::runtime::Runtime::new() {
        Ok(rt) => println!("{}", rt.block_on(double(8))),
        Err(e) => println!("{e}"),
    }
}
