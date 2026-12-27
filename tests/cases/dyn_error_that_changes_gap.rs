//@ gap: as dyn Error: what it shows may change, and is read as it is shown
//! An error that shows an atomic, made a `dyn Error`: the enum's `Display` can read none.
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
#[derive(Debug)]
struct Told { at: Arc<AtomicUsize> }
#[derive(Debug)]
enum Outer { Plain(u32), Told(Told) }
impl fmt::Display for Told {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "told {}", self.at.load(Ordering::Relaxed)) }
}
impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { match self { Outer::Plain(n) => write!(f, "plain {n}"), Outer::Told(t) => write!(f, "outer {t}") } }
}
impl Error for Told {}
impl Error for Outer {}
fn fails(n: u32, at: &Arc<AtomicUsize>) -> Result<(), Box<dyn Error>> {
    at.fetch_add(1, Ordering::Relaxed);
    if n == 0 { Err(Box::new(Outer::Plain(4))) } else if n == 1 { Err(Outer::Told(Told { at: at.clone() }).into()) } else { Ok(()) }
}
fn main() {
    let at = Arc::new(AtomicUsize::new(0));
    for n in 0..3 { match fails(n, &at) { Ok(()) => println!("ok"), Err(e) => println!("{e}") } }
}
