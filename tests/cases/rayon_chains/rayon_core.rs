//! A stand-in for rayon_core, at the paths the real crate has: one item after another.

#[derive(Debug)]
pub struct ThreadPoolBuildError;

pub struct ThreadPool {
    threads: usize,
}

#[derive(Default)]
pub struct ThreadPoolBuilder {
    threads: usize,
}

impl ThreadPool {
    pub fn install<R>(&self, f: impl FnOnce() -> R) -> R {
        let outside = DEPTH.get();
        DEPTH.set(Some(self.threads));
        let r = f();
        DEPTH.set(outside);
        r
    }
}

impl ThreadPoolBuilder {
    pub fn new() -> Self {
        ThreadPoolBuilder { threads: 0 }
    }
    pub fn num_threads(mut self, n: usize) -> Self {
        self.threads = n;
        self
    }
    pub fn thread_name(self, _name: impl FnMut(usize) -> String + 'static) -> Self {
        self
    }
    pub fn build(self) -> Result<ThreadPool, ThreadPoolBuildError> {
        Ok(ThreadPool { threads: self.threads })
    }
}

thread_local! {
    static DEPTH: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

pub fn current_num_threads() -> usize {
    DEPTH.get().unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

pub fn current_thread_index() -> Option<usize> {
    DEPTH.get().map(|_| 0)
}
