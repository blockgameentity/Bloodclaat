//@ gaps-in: regex-automata

//! A pool whose maker is a boxed `dyn Fn` over a shared `dyn` engine, as regex-automata's meta regex has.
use regex_automata::util::pool::{Pool, PoolGuard};
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::Arc;

#[derive(Debug)]
struct Cache {
    seen: Vec<u32>,
}

type MakeCache = Box<dyn Fn() -> Cache + Send + Sync + UnwindSafe + RefUnwindSafe>;
type CachePool = Pool<Cache, MakeCache>;
type Guard<'a> = PoolGuard<'a, Cache, MakeCache>;

trait Strategy: Send + Sync + RefUnwindSafe + UnwindSafe + 'static {
    fn create_cache(&self) -> Cache;
    fn is_match(&self, cache: &mut Cache, input: &str) -> bool;
}

struct Longer {
    than: usize,
}

struct Holds {
    what: String,
}

impl Strategy for Longer {
    fn create_cache(&self) -> Cache {
        println!("a cache for longer than {}", self.than);
        Cache { seen: vec![self.than as u32] }
    }

    fn is_match(&self, cache: &mut Cache, input: &str) -> bool {
        cache.seen.push(input.len() as u32);
        input.len() > self.than
    }
}

impl Strategy for Holds {
    fn create_cache(&self) -> Cache {
        println!("a cache for {:?}", self.what);
        Cache { seen: Vec::new() }
    }

    fn is_match(&self, cache: &mut Cache, input: &str) -> bool {
        cache.seen.push(1);
        input.contains(&self.what)
    }
}

struct Imp {
    strat: Arc<dyn Strategy>,
    name: String,
}

struct Matcher {
    imp: Arc<Imp>,
    pool: CachePool,
}

impl Matcher {
    fn new(name: &str) -> Matcher {
        let strat: Arc<dyn Strategy> = match name.len() {
            0 => Arc::new(Longer { than: 2 }),
            _ => Arc::new(Holds { what: name.to_string() }),
        };
        let pool = {
            let strat = Arc::clone(&strat);
            let create: MakeCache = Box::new(move || strat.create_cache());
            Pool::new(create)
        };
        Matcher { imp: Arc::new(Imp { strat, name: name.to_string() }), pool }
    }

    fn is_match(&self, input: &str) -> bool {
        let mut guard = self.pool.get();
        let result = self.imp.strat.is_match(&mut guard, input);
        PoolGuard::put(guard);
        result
    }

    fn steps<'m>(&'m self, left: usize) -> Steps<'m> {
        Steps { cache: self.pool.get(), matcher: self, left }
    }
}

/// Holds its guard, as an iterator over matches does.
struct Steps<'m> {
    cache: Guard<'m>,
    matcher: &'m Matcher,
    left: usize,
}

impl Iterator for Steps<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        self.matcher.imp.strat.is_match(&mut self.cache, "abc");
        Some(self.cache.seen.len())
    }
}

fn main() {
    let short = Matcher::new("");
    let holds = Matcher::new("needle");
    println!("{} {}", short.is_match("ab"), short.is_match("abc"));
    println!("{} {}", holds.is_match("a needle"), holds.is_match("a nail"));
    println!("{} {}", holds.imp.name, holds.is_match("needles"));
    drop(holds);
    for step in short.steps(3) {
        println!("{step}");
    }
    println!("{}", short.is_match("a"));
}
