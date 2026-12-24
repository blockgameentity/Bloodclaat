// What Rust runs for the case. The translator maps the crate by its name onto its own pool, so
// nothing here is translated.
use std::sync::{Arc, Mutex};

pub trait Clear {
    fn clear(&mut self);
}

pub mod pool {
    use super::*;

    struct Entry<T> {
        value: Arc<T>,
        generation: usize,
        guards: usize,
        used: bool,
        marked: bool,
    }

    pub struct Pool<T> {
        entries: Mutex<Vec<Entry<T>>>,
    }

    pub struct Ref<'a, T: Default + Clear> {
        pool: &'a Pool<T>,
        key: usize,
        value: Option<Arc<T>>,
    }

    impl<T: Default + Clear> Pool<T> {
        pub fn new() -> Self {
            Pool { entries: Mutex::new(Vec::new()) }
        }

        pub fn create_with(&self, init: impl FnOnce(&mut T)) -> Option<usize> {
            let mut entries = self.entries.lock().unwrap();
            let at = match entries.iter().position(|e| !e.used) {
                Some(at) => at,
                None => {
                    entries.push(Entry { value: Arc::new(T::default()), generation: 0, guards: 0, used: false, marked: false });
                    entries.len() - 1
                }
            };
            let entry = &mut entries[at];
            init(Arc::get_mut(&mut entry.value).unwrap());
            entry.used = true;
            Some(at + entry.generation * 1000)
        }

        pub fn get(&self, key: usize) -> Option<Ref<'_, T>> {
            let mut entries = self.entries.lock().unwrap();
            let entry = entries.get_mut(key % 1000)?;
            if !entry.used || entry.marked || entry.generation != key / 1000 {
                return None;
            }
            entry.guards += 1;
            Some(Ref { pool: self, key, value: Some(entry.value.clone()) })
        }

        pub fn clear(&self, key: usize) -> bool {
            let mut entries = self.entries.lock().unwrap();
            let Some(entry) = entries.get_mut(key % 1000) else { return false };
            if !entry.used || entry.generation != key / 1000 {
                return false;
            }
            entry.marked = true;
            if entry.guards == 0 {
                finish(entry);
            }
            true
        }
    }

    fn finish<T: Clear>(entry: &mut Entry<T>) {
        Arc::get_mut(&mut entry.value).unwrap().clear();
        entry.generation += 1;
        entry.used = false;
        entry.marked = false;
    }

    impl<T: Default + Clear> Ref<'_, T> {
        pub fn key(&self) -> usize {
            self.key
        }
    }

    impl<T: Default + Clear> std::ops::Deref for Ref<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.value.as_ref().unwrap()
        }
    }

    impl<T: Default + Clear> Drop for Ref<'_, T> {
        fn drop(&mut self) {
            self.value = None;
            let mut entries = self.pool.entries.lock().unwrap();
            let entry = &mut entries[self.key % 1000];
            entry.guards -= 1;
            if entry.guards == 0 && entry.marked {
                finish(entry);
            }
        }
    }
}

pub use pool::Pool;
