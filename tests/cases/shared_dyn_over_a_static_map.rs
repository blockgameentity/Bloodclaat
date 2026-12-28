// `Arc<dyn Hook>` whose hook counts in an `Arc` of its own that a static map hands out, as the AWS SDK's
// retry strategy keeps its token bucket: what is read through the `Arc` reaches the same counter.
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

struct AtomicF32 {
    storage: AtomicU32,
}

impl AtomicF32 {
    fn new(value: f32) -> Self {
        Self { storage: AtomicU32::new(value.to_bits()) }
    }
    fn load(&self) -> f32 {
        f32::from_bits(self.storage.load(Ordering::Relaxed))
    }
    fn store(&self, value: f32) {
        self.storage.store(value.to_bits(), Ordering::Relaxed)
    }
}

impl Clone for AtomicF32 {
    fn clone(&self) -> Self {
        AtomicF32::new(self.load())
    }
}

#[derive(Clone)]
struct Bucket {
    tokens: Arc<AtomicF32>,
    reward: f32,
}

struct Partitions<K, V> {
    inner: OnceLock<Mutex<HashMap<K, V>>>,
}

impl<K, V> Partitions<K, V> {
    const fn new() -> Self {
        Self { inner: OnceLock::new() }
    }
}

impl<K: Eq + Hash, V: Clone> Partitions<K, V> {
    fn get_or_init(&self, key: K, init: impl FnOnce() -> V) -> V {
        let mut map = self.inner.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
        map.entry(key).or_insert_with(init).clone()
    }
}

static BUCKETS: Partitions<String, Bucket> = Partitions::new();
static LIMITS: Partitions<u32, Limit> = Partitions::new();

#[derive(Clone)]
struct Limit {
    seen: Arc<Mutex<Vec<u32>>>,
}

trait Hook: Send + Sync {
    fn name(&self) -> &'static str;
    fn after(&self) -> f32;
}

struct Reward {
    bucket: Bucket,
}

impl Hook for Reward {
    fn name(&self) -> &'static str {
        "reward"
    }
    fn after(&self) -> f32 {
        self.bucket.tokens.store(self.bucket.tokens.load() + self.bucket.reward);
        self.bucket.tokens.load()
    }
}

struct Quiet;

impl Drop for Quiet {
    fn drop(&mut self) {
        println!("quiet dropped");
    }
}

impl Hook for Quiet {
    fn name(&self) -> &'static str {
        "quiet"
    }
    fn after(&self) -> f32 {
        0.0
    }
}

#[derive(Clone)]
struct SharedHook(Arc<dyn Hook>);

impl SharedHook {
    fn new<T: Hook + 'static>(hook: T) -> Self {
        SharedHook(Arc::new(hook))
    }
}

fn bucket(of: &str) -> Bucket {
    BUCKETS.get_or_init(of.to_string(), || Bucket { tokens: Arc::new(AtomicF32::new(1.0)), reward: 0.25 })
}

fn main() {
    let hooks = vec![SharedHook::new(Reward { bucket: bucket("a") }), SharedHook::new(Quiet), SharedHook::new(Reward { bucket: bucket("b") })];
    let again = hooks.clone();
    for h in hooks.iter().chain(again.iter()) {
        println!("{} {}", h.0.name(), h.0.after());
    }
    drop(hooks);
    println!("one holder left");
    println!("{}", again[0].0.after());
    // The map's own holder has seen all of it, and a clone of the number is a number of its own.
    let seen = bucket("a");
    let apart = AtomicF32::clone(&seen.tokens);
    apart.store(9.0);
    println!("{} {} {}", seen.tokens.load(), apart.load(), bucket("b").tokens.load());
    for n in [3, 4, 3] {
        let limit = LIMITS.get_or_init(n, || {
            println!("made {n}");
            Limit { seen: Arc::new(Mutex::new(vec![n])) }
        });
        limit.seen.lock().unwrap().push(n * 2);
        println!("{:?} {}", limit.seen.lock().unwrap(), Arc::strong_count(&limit.seen));
    }
}
