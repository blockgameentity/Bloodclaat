// A registry of spans as `tracing_subscriber` keeps one: two holders of one pool, a count that changes
// through a guard, and a span closed while a guard of it is held.
use sharded_slab::{pool::Ref, Clear, Pool};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Span {
    name: String,
    refs: AtomicUsize,
    uses: u64,
}

impl Default for Span {
    fn default() -> Self {
        Span { name: String::new(), refs: AtomicUsize::new(0), uses: 0 }
    }
}

impl Clear for Span {
    fn clear(&mut self) {
        println!("clear {} refs {} uses {}", self.name, self.refs.load(Ordering::SeqCst), self.uses);
        self.name.clear();
    }
}

struct Registry {
    spans: Pool<Span>,
}

impl Registry {
    fn open(&self, name: &str) -> usize {
        self.spans
            .create_with(|span| {
                span.name.push_str(name);
                span.uses += 1;
                span.refs.store(1, Ordering::SeqCst);
            })
            .unwrap()
    }

    fn span(&self, key: usize) -> Option<Ref<'_, Span>> {
        self.spans.get(key)
    }

    fn show(&self, what: &str, key: usize) {
        match self.span(key) {
            Some(span) => println!("{what}: {} refs {} uses {}", span.name, span.refs.load(Ordering::SeqCst), span.uses),
            None => println!("{what}: gone"),
        }
    }
}

fn close_held(registry: &Registry, other: &Registry, key: usize) {
    let guard = registry.span(key).unwrap();
    guard.refs.fetch_add(1, Ordering::SeqCst);
    other.show("through the other", key);
    println!("same key {}", guard.key() == key);
    println!("cleared {}", other.spans.clear(key));
    other.show("after clear", key);
    println!("guard still reads {} refs {}", guard.name, guard.refs.load(Ordering::SeqCst));
}

fn main() {
    let registry = Arc::new(Registry { spans: Pool::new() });
    let other = registry.clone();
    let a = registry.open("a");
    let b = other.open("b");
    println!("keys differ {}", a != b);
    close_held(&registry, &other, a);
    println!("guard gone");
    println!("clear again {}", registry.spans.clear(a));
    let c = registry.open("c");
    println!("new key {}", c != a && c != b);
    registry.show("old", a);
    other.show("new", c);
    other.show("kept", b);
    println!("cleared {}", registry.spans.clear(b));
    registry.show("b", b);
}
