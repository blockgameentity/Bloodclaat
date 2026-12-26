//! Temporaries with drop work that a method only looks at.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Library {
    _handle: Noisy,
}

struct Books {
    by_id: HashMap<u32, Arc<Noisy>>,
    bytes: u32,
}

fn open(n: u32) -> Result<Library, String> {
    if n == 0 { Err("no".to_string()) } else { Ok(Library { _handle: Noisy("lib") }) }
}

fn probe(n: u32) -> bool {
    let _outer = Noisy("outer");
    #[cfg(target_os = "linux")]
    {
        unsafe { open(n) }.is_ok()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = n;
        false
    }
}

static BOOKS: std::sync::LazyLock<Mutex<Books>> =
    std::sync::LazyLock::new(|| Mutex::new(Books { by_id: HashMap::new(), bytes: 5 }));

fn forget(id: u32) {
    let mut reg = BOOKS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if reg.by_id.remove(&id).is_some() {
        reg.bytes -= 1;
        println!("removed {}", reg.bytes);
    }
    println!("end forget");
}

fn main() {
    println!("{}", probe(1));
    println!("{}", probe(0));
    BOOKS.lock().unwrap().by_id.insert(1, Arc::new(Noisy("entry")));
    let kept = Arc::new(Noisy("kept"));
    BOOKS.lock().unwrap().by_id.insert(2, kept.clone());
    forget(1);
    forget(1);
    forget(2);
    println!("still {}", kept.0);
}
