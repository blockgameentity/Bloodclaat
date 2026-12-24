//@ gap: a generic type that holds itself
// A thread-local whose initializer calls a function Blood cannot write, for a type that holds
// itself: the program still loads, and says what is not translated.
use std::sync::OnceLock;

struct Link<T> {
    next: Option<Box<Link<T>>>,
    value: T,
}

// Nothing copies a type that an impl of a trait is written for, so this one still cannot be written.
trait Named {
    fn name(&self) -> u32;
}

impl<T> Named for Link<T> {
    fn name(&self) -> u32 {
        1
    }
}

struct Collector {
    list: Link<u32>,
}

impl Collector {
    fn new() -> Collector {
        Collector { list: Link { next: None, value: 4 } }
    }

    fn register(&self) -> u32 {
        self.list.value + self.list.next.is_some() as u32
    }
}

fn collector() -> &'static Collector {
    static COLLECTOR: OnceLock<Collector> = OnceLock::new();
    COLLECTOR.get_or_init(Collector::new)
}

thread_local! {
    static HANDLE: u32 = collector().register();
}

fn main() {
    println!("before");
    HANDLE.with(|h| println!("{h}"));
}
