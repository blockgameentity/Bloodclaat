// A trait whose method needs effects (it hands on to a `dyn` that writes to a static), implemented for
// numbers and text by a macro and seen as `dyn`, as `tracing_core`'s `Value` is.
use std::error::Error;
use std::num::{NonZeroU32, NonZeroU64};
use std::sync::Mutex;

trait Visit {
    fn number(&mut self, name: &str, v: u64);
    fn text(&mut self, name: &str, v: &str);
}

static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Log {
    seen: u32,
}

impl Visit for Log {
    fn number(&mut self, name: &str, v: u64) {
        self.seen += 1;
        LINES.lock().unwrap().push(format!("{name}={v}"));
    }
    fn text(&mut self, name: &str, v: &str) {
        self.seen += 1;
        LINES.lock().unwrap().push(format!("{name}={v:?}"));
    }
}

trait Value {
    fn record(&self, name: &str, visitor: &mut dyn Visit);
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl Value for $t {
            fn record(&self, name: &str, visitor: &mut dyn Visit) {
                visitor.number(name, *self as u64)
            }
        }
    )*};
}
numbers!(u64, u32, i16, bool);

// Blood has these as the integers above.
impl Value for NonZeroU64 {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        self.get().record(name, visitor)
    }
}

impl Value for NonZeroU32 {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.number(name, self.get() as u64)
    }
}

impl Value for str {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.text(name, self)
    }
}

// The second hands on to the first, which is another type in Rust alone.
impl Value for dyn Error + 'static {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        visitor.text(name, &self.to_string())
    }
}

impl Value for dyn Error + Send + Sync + 'static {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        (self as &dyn Error).record(name, visitor);
        visitor.number(name, 1)
    }
}

struct Empty;

impl Value for Empty {
    fn record(&self, _: &str, _: &mut dyn Visit) {}
}

struct Twice(u32);

impl Value for Twice {
    fn record(&self, name: &str, visitor: &mut dyn Visit) {
        self.0.record(name, visitor);
        self.0.record(name, visitor);
    }
}

fn all(values: &[(&str, &dyn Value)], visitor: &mut dyn Visit) {
    for (name, v) in values {
        v.record(name, visitor);
    }
}

fn main() {
    let mut log = Log { seen: 0 };
    let (n, m) = (NonZeroU64::new(5).unwrap(), NonZeroU32::new(6).unwrap());
    let word = String::from("said");
    all(&[("a", &7u64), ("b", &8u32), ("c", &-1i16), ("d", &true), ("e", &Empty), ("f", &Twice(3)), ("n", &n), ("m", &m)], &mut log);
    "text".record("g", &mut log);
    n.record("h", &mut log);
    word.as_str().record("i", &mut log);
    let plain: Box<dyn Error> = "no".parse::<u8>().unwrap_err().into();
    plain.record("j", &mut log);
    let sent: Box<dyn Error + Send + Sync> = "never".into();
    sent.record("k", &mut log);
    println!("{}", log.seen);
    for l in LINES.lock().unwrap().iter() {
        println!("{l}");
    }
}
