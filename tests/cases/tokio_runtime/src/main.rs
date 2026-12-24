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
    runtime.block_on(signals());
}

/// Signals the program sends itself.
fn kill(which: &str, after: &str) -> std::process::Child {
    std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("sleep {after}; kill -{which} {}", std::process::id()))
        .spawn()
        .expect("a shell")
}

async fn signals() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminate = signal(SignalKind::terminate()).expect("a listener");
    let mut hangup = signal(SignalKind::hangup()).expect("a listener");
    let mut first = kill("TERM", "0.1");
    terminate.recv().await;
    println!("terminated");
    first.wait().unwrap();
    let mut second = kill("HUP", "0.1");
    tokio::select! {
        _ = terminate.recv() => println!("term again"),
        _ = hangup.recv() => println!("hung up"),
        _ = tokio::time::sleep(Duration::from_secs(30)) => println!("late"),
    }
    second.wait().unwrap();
    let mut third = kill("INT", "0.2");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => println!("interrupted"),
        _ = tokio::time::sleep(Duration::from_secs(30)) => println!("late"),
    }
    third.wait().unwrap();
    let mut fourth = kill("INT", "0.1");
    tokio::signal::ctrl_c().await.unwrap();
    println!("interrupted again");
    fourth.wait().unwrap();
}
