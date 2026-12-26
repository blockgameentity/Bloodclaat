//! Borrows through an `Arc` before a `?`, and temporaries looked at by a function's last
//! expression.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct Image(&'static str);

impl Drop for Image {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Tracked {
    image: Arc<Image>,
    bytes: u64,
}

struct Shared {
    timeline: Arc<Image>,
}

struct Runner {
    shared: Shared,
}

struct View(Image);

fn with_range(image: &Image, n: u64) -> Result<View, String> {
    if n == 0 { Err("empty".to_string()) } else { println!("view of {}", image.0); Ok(View(Image("view"))) }
}

fn insert(tracked: &Arc<Tracked>) -> Option<bool> {
    let view = with_range(&tracked.image, tracked.bytes).ok()?;
    println!("made {}", (view.0).0);
    Some(true)
}

fn run(runner: &Runner, n: u64) -> Result<u64, String> {
    let slot = with_range(&runner.shared.timeline, n)?;
    println!("slot {}", (slot.0).0);
    Ok(n)
}

struct Whole {
    image: Image,
    bytes: u64,
}

fn insert_whole(whole: &Arc<Whole>) -> Option<bool> {
    let view = with_range(&whole.image, whole.bytes + whole.image.0.len() as u64).ok()?;
    println!("made {}", (view.0).0);
    Some(true)
}

struct Books {
    by_id: HashMap<u32, Arc<Image>>,
    bytes: u32,
}

static BOOKS: std::sync::LazyLock<Mutex<Books>> =
    std::sync::LazyLock::new(|| Mutex::new(Books { by_id: HashMap::new(), bytes: 5 }));

fn forget(id: &Arc<Tracked>) {
    let mut reg = BOOKS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if reg.by_id.remove(&(id.bytes as u32)).is_some() {
        reg.bytes -= 1;
        println!("removed {}", reg.bytes);
    }
}

enum Built {
    Done(Option<Image>),
    Failed,
}

fn make(all: &[Arc<String>], one: &str) -> Built {
    println!("make {} {one}", all.len());
    if one.is_empty() { Built::Failed } else { Built::Done(Some(Image("built"))) }
}

fn warm(shaders: Vec<Arc<String>>) -> bool {
    let Some(shader) = shaders.iter().find(|s| s.len() > 1) else {
        return false;
    };
    matches!(make(&shaders, shader), Built::Done(Some(_)))
}

fn main() {
    let tracked = Arc::new(Tracked { image: Arc::new(Image("image")), bytes: 1 });
    println!("{:?}", insert(&tracked));
    println!("{:?}", insert(&Arc::new(Tracked { image: Arc::new(Image("other")), bytes: 0 })));
    let runner = Runner { shared: Shared { timeline: Arc::new(Image("timeline")) } };
    println!("{:?}", run(&runner, 1));
    println!("{:?}", run(&runner, 0));
    BOOKS.lock().unwrap().by_id.insert(1, Arc::new(Image("entry")));
    forget(&tracked);
    forget(&tracked);
    println!("{}", warm(vec![Arc::new("cs".to_string())]));
    println!("{}", warm(vec![]));
    let whole = Arc::new(Whole { image: Image("whole"), bytes: 1 });
    let again = whole.clone();
    println!("{:?}", insert_whole(&whole));
    drop(whole);
    println!("one left {}", again.bytes);
}
