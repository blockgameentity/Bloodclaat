//! Caches that a program fills by closures of its own.

use std::future::Future;
use std::sync::{Arc, Mutex};
use tokio::sync::{OnceCell, RwLock};

/// Keeps what was loaded until it is cleared.
pub struct Loaded<T> {
    value: Arc<RwLock<OnceCell<(T, u32)>>>,
}

impl<T: Clone> Loaded<T> {
    pub fn new() -> Self {
        Loaded { value: Arc::new(RwLock::new(OnceCell::new())) }
    }

    pub async fn get_or_load<F, Fut, E>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<(T, u32), E>>,
    {
        let lock = self.value.read().await;
        let future = lock.get_or_try_init(f);
        future.await.map(|(value, _age)| value.clone())
    }
}

/// Answers its error once, to the first who asks.
pub struct Taken<T, E> {
    cell: OnceCell<Result<Arc<T>, Mutex<E>>>,
}

impl<T, E> Taken<T, E> {
    pub fn new() -> Self {
        Taken { cell: OnceCell::new() }
    }

    pub async fn get_or_init<F, Fut>(&self, init: F, taken: E) -> Result<Arc<T>, E>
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

/// Runs what it is given until that says so, by handing it on.
pub async fn twice<F, Fut>(f: F) -> u32
where
    F: Fn(u32) -> Fut,
    Fut: Future<Output = u32>,
{
    let first = f(1).await;
    first + f(2).await
}
