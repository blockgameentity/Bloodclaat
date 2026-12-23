use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, RwLock};

struct Tracked<T> {
    inner: RwLock<T>,
}

impl<T> Tracked<T> {
    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.inner.read().unwrap())
    }
}

struct Book<K> {
    held: Mutex<HashMap<u64, K>>,
}

impl<K: Clone> Book<K> {
    fn put(&self, at: u64, k: K) {
        self.held.lock().unwrap().insert(at, k);
    }
    fn get(&self, at: u64) -> Option<K> {
        self.held.lock().unwrap().get(&at).cloned()
    }
}

static IMPORTS: LazyLock<Tracked<Vec<u32>>> = LazyLock::new(|| Tracked { inner: RwLock::new(vec![4, 5]) });
static BOOK: LazyLock<Book<Arc<String>>> = LazyLock::new(|| Book { held: Mutex::new(HashMap::new()) });

pub fn run() -> String {
    BOOK.put(1, Arc::new("one".to_string()));
    let n = IMPORTS.with(|v| v.len());
    let all = IMPORTS.inner.read().unwrap();
    format!("{n} {} {:?}", all[1], BOOK.get(1))
}
