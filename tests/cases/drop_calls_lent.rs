//! Calls that end nothing, or end only what they reject: `retain` on maps, `back_mut`, `inspect_err`,
//! `map_or` with a pointer.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Reader {
    files: HashMap<u32, Loud>,
    tree: BTreeMap<u32, Loud>,
}

impl Reader {
    fn forget_gone(&mut self, tids: &[u32]) {
        if self.files.len() > 1 {
            self.files.retain(|t, _| tids.contains(t));
        }
        self.tree.retain(|t, held| {
            println!("look {t}");
            held.0 += 1;
            tids.contains(t)
        });
    }
}

fn tail(all: &mut VecDeque<Loud>, to: u32) -> bool {
    let Some(last) = all.back_mut() else { return false };
    last.0 = to;
    true
}

fn spawn(n: u32) -> Result<Loud, String> {
    if n == 0 { Err("no worker".to_string()) } else { Ok(Loud(n)) }
}

fn worker(n: u32) -> Option<Loud> {
    spawn(n).inspect_err(|e| println!("inline: {e}")).ok()
}

fn out(found: &Option<Arc<Loud>>) -> *const Loud {
    found.clone().map_or(std::ptr::null(), Arc::into_raw)
}

fn main() {
    let mut r = Reader { files: HashMap::new(), tree: BTreeMap::new() };
    r.files.insert(1, Loud(10));
    r.files.insert(2, Loud(20));
    for k in 1..4 {
        r.tree.insert(k, Loud(k * 100));
    }
    r.forget_gone(&[1, 3]);
    println!("kept {} {}", r.files.len(), r.tree.len());
    drop(r);

    let mut all = VecDeque::new();
    println!("{}", tail(&mut all, 1));
    all.push_back(Loud(4));
    all.push_back(Loud(5));
    println!("{}", tail(&mut all, 6));
    drop(all);

    println!("{}", worker(0).is_none());
    println!("{}", worker(7).is_some());

    let found = Some(Arc::new(Loud(9)));
    let raw = out(&found);
    println!("{} {}", raw.is_null(), out(&None).is_null());
    drop(unsafe { Arc::from_raw(raw) });
    println!("given back");
    drop(found);
}
