use std::sync::atomic::{AtomicU8, Ordering};

// Statics inside functions, of structs with atomics that a `const fn` makes, as opus_pure's
// FeatureCache.
struct FeatureCache(AtomicU8);

impl FeatureCache {
    const fn new() -> Self {
        FeatureCache(AtomicU8::new(0))
    }

    fn get(&self, probe: impl FnOnce() -> bool) -> bool {
        match self.0.load(Ordering::Relaxed) {
            0 => {
                let found = probe();
                self.0.store(if found { 1 } else { 2 }, Ordering::Relaxed);
                found
            }
            known => known == 1,
        }
    }
}

fn first(answer: bool) -> bool {
    static CACHE: FeatureCache = FeatureCache::new();
    CACHE.get(|| {
        println!("probed first");
        answer
    })
}

fn second(answer: bool) -> bool {
    static CACHE: FeatureCache = FeatureCache::new();
    CACHE.get(|| {
        println!("probed second");
        answer
    })
}

fn main() {
    println!("{} {}", first(true), first(false));
    println!("{} {}", second(false), second(true));
}
