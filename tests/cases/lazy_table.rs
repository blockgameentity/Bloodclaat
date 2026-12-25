use std::ops::Deref;
use std::sync::OnceLock;

struct Lazy<T> {
    cell: OnceLock<T>,
}

impl<T> Lazy<T> {
    const fn new() -> Self {
        Self { cell: OnceLock::new() }
    }
}

impl<T: Default> Deref for Lazy<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.cell.get_or_init(T::default)
    }
}

struct Table {
    size: u32,
    name: &'static str,
}

impl Default for Table {
    fn default() -> Self {
        Table { size: 7, name: "keys" }
    }
}

static HANDLE: Lazy<Table> = Lazy::new();

static PLAIN: Table = Table { size: 3, name: "plain" };

static CHOSEN: OnceLock<&'static Table> = OnceLock::new();

fn main() {
    println!("{} {}", HANDLE.size, HANDLE.name);
    let chosen = CHOSEN.get_or_init(|| &PLAIN);
    println!("{} {}", chosen.size, chosen.name);
}
