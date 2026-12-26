//! A method that is only `get_or_insert_with` on an `Option` of its receiver, whose `&mut` is given
//! to a call, as regex-automata's PikeVMCache hands out its cache.
#[derive(Clone, Debug)]
struct Cache {
    stack: Vec<u32>,
    uses: usize,
}

struct Engine {
    size: u32,
}

#[derive(Clone, Debug)]
struct EngineCache(Option<Cache>);

impl Engine {
    fn create_cache(&self) -> Cache {
        println!("made for {}", self.size);
        Cache { stack: vec![self.size], uses: 0 }
    }

    fn is_match(&self, cache: &mut Cache, input: &str) -> bool {
        cache.uses += 1;
        cache.stack.push(input.len() as u32);
        cache.stack.iter().sum::<u32>() > self.size * 2
    }
}

impl EngineCache {
    fn none() -> EngineCache {
        EngineCache(None)
    }

    fn get(&mut self, engine: &Engine) -> &mut Cache {
        self.0.get_or_insert_with(|| engine.create_cache())
    }

    fn reset(&mut self, engine: &Engine) {
        self.get(engine).stack.clear();
    }

    fn uses(&self) -> usize {
        self.0.as_ref().map_or(0, |c| c.uses)
    }
}

struct Outer(Engine);

impl Outer {
    fn is_match(&self, cache: &mut EngineCache, input: &str) -> bool {
        self.0.is_match(cache.get(&self.0), input)
    }

    /// The value is there already, and a number stands before it.
    fn again(&self, cache: &mut EngineCache, input: &str) -> bool {
        push(self.0.size, cache.0.as_mut().unwrap());
        self.0.is_match(cache.0.as_mut().unwrap(), input)
    }
}

fn push(n: u32, cache: &mut Cache) {
    cache.stack.push(n);
}

fn main() {
    let outer = Outer(Engine { size: 3 });
    let mut cache = EngineCache::none();
    println!("{}", cache.uses());
    println!("{}", outer.is_match(&mut cache, "ab"));
    println!("{}", outer.is_match(&mut cache, "abcd"));
    println!("{} {:?}", cache.uses(), cache);
    println!("{} {:?}", outer.again(&mut cache, "x"), cache);
    cache.reset(&outer.0);
    println!("{:?}", cache);
    let held = cache.get(&outer.0);
    held.uses = 10;
    held.stack.push(7);
    println!("{:?}", cache);
    let mut other = EngineCache::none();
    other.reset(&outer.0);
    println!("{}", other.uses());
}
