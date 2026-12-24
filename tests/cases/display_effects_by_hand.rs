use std::fmt::Write;
use std::sync::atomic::{AtomicU32, Ordering};

static SHOWN: AtomicU32 = AtomicU32::new(0);

struct Counted {
    text: &'static str,
}

impl std::fmt::Display for Counted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = SHOWN.fetch_add(1, Ordering::Relaxed);
        write!(f, "{}#{n}", self.text)
    }
}

impl Counted {
    fn joined(&self) -> String {
        let mut out = String::new();
        let _ = write!(&mut out, "[{self}]");
        out
    }
}

fn main() {
    let c = Counted { text: "a" };
    println!("{c} {c:>6}|");
    println!("{}", c.joined());
    println!("{}", format!("{}", &c));
    println!("{}", c.to_string());
    let held = vec![Counted { text: "b" }];
    let names: Vec<String> = held.iter().map(|x| x.to_string()).collect();
    println!("{names:?} {}", held[0].text);
}
