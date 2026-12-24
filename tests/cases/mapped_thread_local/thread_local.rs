// A stand-in that only Rust runs: the translator maps the crate by its name.
use std::sync::Mutex;
use std::thread::ThreadId;

pub struct ThreadLocal<T: Send> {
    values: Mutex<Vec<(ThreadId, Box<T>)>>,
}

impl<T: Send> ThreadLocal<T> {
    pub fn new() -> Self {
        ThreadLocal { values: Mutex::new(Vec::new()) }
    }

    pub fn get(&self) -> Option<&T> {
        let id = std::thread::current().id();
        let values = self.values.lock().unwrap();
        let found: Option<*const T> = values.iter().find(|v| v.0 == id).map(|v| &*v.1 as *const T);
        // A value is boxed and never removed while the whole lives.
        found.map(|p| unsafe { &*p })
    }

    pub fn get_or_default(&self) -> &T
    where
        T: Default,
    {
        if self.get().is_none() {
            let id = std::thread::current().id();
            self.values.lock().unwrap().push((id, Box::new(T::default())));
        }
        self.get().unwrap()
    }
}

impl<T: Send> Default for ThreadLocal<T> {
    fn default() -> Self {
        Self::new()
    }
}
