//! A handle whose holding only the declaration ten below it says: the last type has a `Drop`, and
//! each above holds an `Arc` of the next, outermost declared first.
use std::sync::Arc;

struct Level0 {
    next: Arc<Level1>,
}

struct Level1 {
    next: Arc<Level2>,
}

struct Level2 {
    next: Arc<Level3>,
}

struct Level3 {
    next: Arc<Level4>,
}

struct Level4 {
    next: Arc<Level5>,
}

struct Level5 {
    next: Arc<Level6>,
}

struct Level6 {
    next: Arc<Level7>,
}

struct Level7 {
    next: Arc<Level8>,
}

struct Level8 {
    next: Arc<Level9>,
}

struct Level9 {
    next: Arc<Level10>,
}

struct Level10 {
    id: u32,
}

impl Drop for Level10 {
    fn drop(&mut self) {
        LOG.lock().unwrap().push(self.id);
    }
}

static LOG: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

fn chain(id: u32) -> Level0 {
    let last = Arc::new(Level10 { id });
    let at9 = Arc::new(Level9 { next: last });
    let at8 = Arc::new(Level8 { next: at9 });
    let at7 = Arc::new(Level7 { next: at8 });
    let at6 = Arc::new(Level6 { next: at7 });
    let at5 = Arc::new(Level5 { next: at6 });
    let at4 = Arc::new(Level4 { next: at5 });
    let at3 = Arc::new(Level3 { next: at4 });
    let at2 = Arc::new(Level2 { next: at3 });
    let at1 = Arc::new(Level1 { next: at2 });
    Level0 { next: at1 }
}

pub fn run() -> String {
    let mut out = String::new();
    {
        let top = chain(7);
        let second = top.next.clone();
        let last = second.next.next.next.next.next.next.next.next.next.clone();
        out += &format!("{} {}\n", Arc::strong_count(&second), Arc::strong_count(&last));
        drop(top);
        out += &format!("{} {} {:?}\n", Arc::strong_count(&second), last.id, LOG.lock().unwrap());
    }
    out += &format!("{:?}\n", LOG.lock().unwrap());
    out
}
