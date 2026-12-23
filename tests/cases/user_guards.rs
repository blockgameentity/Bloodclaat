use std::ops::{Deref, DerefMut};
use std::sync::{LazyLock, Mutex, MutexGuard};

#[derive(Default)]
struct Registry { keys: Vec<u64>, hits: u64 }
impl Registry { fn live(&self, a: u64) -> usize { self.keys.iter().filter(|&&k| k >= a).count() } }

struct RegLock(Mutex<Registry>);
struct RegGuard<'a> { g: MutexGuard<'a, Registry>, site: u32 }
impl Deref for RegGuard<'_> { type Target = Registry; fn deref(&self) -> &Registry { &self.g } }
impl DerefMut for RegGuard<'_> { fn deref_mut(&mut self) -> &mut Registry { &mut self.g } }
impl RegLock { fn lock(&self) -> RegGuard<'_> { RegGuard { g: self.0.lock().unwrap(), site: 1 } } }
static REG: LazyLock<RegLock> = LazyLock::new(|| RegLock(Mutex::new(Registry::default())));

pub fn run() -> String {
    REG.lock().keys.push(5);
    REG.lock().keys.push(9);
    let n = REG.lock().live(6);
    let mut g = REG.lock();
    g.hits += 1;
    let h = g.hits + g.site as u64;
    drop(g);
    format!("{n} {h} {}", REG.lock().keys.len())
}
