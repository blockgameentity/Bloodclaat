use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

static SHOWN: AtomicU32 = AtomicU32::new(0);

struct Counted { text: &'static str }

impl fmt::Display for Counted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = SHOWN.fetch_add(1, Ordering::Relaxed);
        write!(f, "{}#{n}", self.text)
    }
}

struct Outer { name: &'static str, inner: Counted }

impl Outer {
    fn made(&self) -> Counted { Counted { text: self.name } }
}

impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = self.made();
        fmt::Display::fmt(&shown, f)?;
        write!(f, " {}", self.inner)
    }
}

enum Value { Shown(Counted), Text(String) }

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Shown(v) => v.fmt(f),
            Value::Text(v) => v.fmt(f),
        }
    }
}

fn main() {
    let o = Outer { name: "o", inner: Counted { text: "i" } };
    println!("{o}");
    let again = format!("{o}");
    println!("{again}");
    println!("{}", Value::Shown(Counted { text: "v" }));
    println!("{}", Value::Text("t".to_string()));
}
