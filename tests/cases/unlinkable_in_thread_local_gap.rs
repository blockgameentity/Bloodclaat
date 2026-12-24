//@ gap: a generic type that holds itself
// A thread-local whose initializer calls a function Blood cannot write, for a type that holds
// itself: the program still loads, and says what is not translated.
use std::sync::OnceLock;

// Nothing copies a type with a constant parameter, so this one cannot be written.
struct Link<T, const N: usize> {
    next: Option<Box<Link<T, N>>>,
    values: [T; N],
}

struct Collector {
    list: Link<u32, 1>,
}

impl Collector {
    fn new() -> Collector {
        Collector { list: Link { next: None, values: [4] } }
    }

    fn register(&self) -> u32 {
        self.list.values[0] + self.list.next.is_some() as u32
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
