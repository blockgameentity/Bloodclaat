// Leaked values of a lock alone, read out of a locked list by index.
use std::sync::Mutex;
struct Rec { n: Mutex<u64> }
static ALL: Mutex<Vec<Option<&'static Rec>>> = Mutex::new(Vec::new());
fn make() -> &'static Rec {
    let r: &'static Rec = Box::leak(Box::new(Rec { n: Mutex::new(0) }));
    ALL.lock().unwrap().push(Some(r));
    r
}
pub fn run() -> String {
    let a = make();
    let c = make();
    let b = ALL.lock().unwrap()[0].unwrap();
    *b.n.lock().unwrap() += 3;
    format!("{} {}", *a.n.lock().unwrap(), *c.n.lock().unwrap())
}
