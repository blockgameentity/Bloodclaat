//! A `OnceCell` filled by the closure that a function is given: at once, through a local, and in a closure of its own.

use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{OnceCell, RwLock};
use tokio::time::sleep;

/// Keeps what was loaded until it is cleared.
struct Loaded<T> {
    value: Arc<RwLock<OnceCell<(T, u32)>>>,
}

impl<T: Clone> Loaded<T> {
    fn new() -> Self {
        Loaded { value: Arc::new(RwLock::new(OnceCell::new())) }
    }

    async fn get_or_load<F, Fut, E>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<(T, u32), E>>,
    {
        let lock = self.value.read().await;
        let future = lock.get_or_try_init(f);
        future.await.map(|(value, _age)| value.clone())
    }

    async fn clear_older(&self, than: u32) -> Option<T> {
        if let Some((value, age)) = self.value.read().await.get() {
            if *age >= than {
                return Some(value.clone());
            }
        }
        let mut lock = self.value.write().await;
        if let Some((_value, age)) = lock.get() {
            if *age < than {
                *lock = OnceCell::new();
            }
        }
        None
    }
}

/// Answers its error once, to the first who asks.
struct Taken<T, E> {
    cell: OnceCell<Result<Arc<T>, Mutex<E>>>,
}

impl<T, E> Taken<T, E> {
    async fn get_or_init<F, Fut>(&self, init: F, taken: E) -> Result<Arc<T>, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let init = || async move { (init)().await.map(Arc::new).map_err(Mutex::new) };
        match self.cell.get_or_init(init).await {
            Ok(value) => Ok(value.clone()),
            Err(e) => {
                let mut locked = e.lock().unwrap();
                Err(std::mem::replace(&mut *locked, taken))
            }
        }
    }
}

async fn load(name: &str, tries: &AtomicU32) -> Result<(String, u32), String> {
    let n = tries.fetch_add(1, Ordering::SeqCst);
    sleep(Duration::from_millis(5)).await;
    if n == 0 {
        return Err(format!("{name} is not there yet"));
    }
    Ok((format!("{name}{n}"), n))
}

#[tokio::main]
async fn main() {
    let tries = AtomicU32::new(0);
    let loaded: Loaded<String> = Loaded::new();
    println!("{:?}", loaded.get_or_load(|| async { load("key", &tries).await }).await);
    println!("{:?}", loaded.get_or_load(|| async { load("key", &tries).await }).await);
    println!("{:?}", loaded.get_or_load(|| load("key", &tries)).await);
    println!("{:?} {:?}", loaded.clear_older(1).await, loaded.clear_older(5).await);
    println!("{:?}", loaded.get_or_load(|| load("again", &tries)).await);

    let once: Taken<u32, String> = Taken { cell: OnceCell::new() };
    let start = 41;
    println!("{:?}", once.get_or_init(move || async move { Ok(start + 1) }, "gone".into()).await);
    println!("{:?}", once.get_or_init(|| async { Ok(7) }, "gone".into()).await);
    let failed: Taken<u32, String> = Taken { cell: OnceCell::new() };
    println!("{:?}", failed.get_or_init(|| async { Err("no file".to_string()) }, "gone".into()).await);
    println!("{:?}", failed.get_or_init(|| async { Ok(7) }, "gone".into()).await);
}
