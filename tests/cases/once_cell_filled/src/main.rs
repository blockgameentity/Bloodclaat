//! `once_cell::sync::OnceCell` in a static, in a field and behind a type of the program's own that only lends.
//@ gaps-in: once_cell
use once_cell::sync::{Lazy, OnceCell};
use std::sync::Mutex;

struct Kept<T> {
    cell: OnceCell<T>,
}

impl<T> Kept<T> {
    const fn new() -> Kept<T> {
        Kept { cell: OnceCell::new() }
    }
    fn get(&self, f: impl FnOnce() -> T) -> &T {
        self.cell.get_or_init(f)
    }
}

#[derive(Debug, Default)]
struct Table {
    names: Vec<String>,
}

fn made() -> Table {
    println!("made");
    Table { names: vec!["a".to_string(), "b".to_string()] }
}

fn table() -> &'static Table {
    static TABLE: Kept<Table> = Kept::new();
    TABLE.get(made)
}

static LIMIT: OnceCell<u64> = OnceCell::new();
static SEEN: Lazy<Mutex<Vec<u64>>> = Lazy::new(|| Mutex::new(vec![7]));

struct Reader {
    line: OnceCell<String>,
}

impl Reader {
    fn line(&self) -> &str {
        self.line.get_or_init(|| {
            println!("read");
            "text".to_string()
        })
    }
}

fn main() {
    println!("{:?} {}", table(), table().names.len());
    println!("{:?} {:?}", LIMIT.get(), LIMIT.set(5));
    println!("{:?} {:?} {}", LIMIT.get(), LIMIT.set(6), LIMIT.get_or_init(|| 9));
    let r = Reader { line: OnceCell::new() };
    println!("{} {}", r.line(), r.line().len());
    let shared = std::sync::Arc::new(OnceCell::new());
    let other = shared.clone();
    std::thread::spawn(move || other.set(3u8)).join().unwrap().unwrap();
    SEEN.lock().unwrap().push(shared.get().copied().unwrap_or(0) as u64);
    println!("{:?}", SEEN.lock().unwrap());
}
