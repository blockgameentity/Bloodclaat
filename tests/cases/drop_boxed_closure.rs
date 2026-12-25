//! A stored closure over a value with a destructor: whoever holds the closure ends what it holds,
//! when Rust drops the box, in the order of the captures.

use std::cell::RefCell;

thread_local! { static LOG: RefCell<String> = RefCell::new(String::new()); }

fn log(line: String) {
    LOG.with(|l| l.borrow_mut().push_str(&format!("{line}\n")));
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("drop {}", self.0));
    }
}

struct Button {
    name: u32,
    on_click: Box<dyn Fn(u32) -> usize>,
}

fn button(name: &'static str) -> Button {
    let held = Noisy(name);
    Button { name: 1, on_click: Box::new(move |x| { let own = &held; own.0.len() + x as usize }) }
}

fn two() -> Button {
    let first = Noisy("first");
    let second = Noisy("second");
    Button { name: 2, on_click: Box::new(move |x| { let (a, b) = (&first, &second); a.0.len() + b.0.len() + x as usize }) }
}

fn plain() -> Button {
    Button { name: 3, on_click: Box::new(|x| x as usize) }
}

fn click(b: &Button) {
    log(format!("button {} {}", b.name, (b.on_click)(1)));
}

fn early(stop: bool) -> Option<()> {
    let b = button("early");
    click(&b);
    let _ = if stop { None } else { Some(()) }?;
    log("went on".to_string());
    Some(())
}

pub fn run() -> String {
    {
        let a = two();
        click(&a);
        log("leaving".to_string());
    }
    let mut b = button("old");
    click(&b);
    b = plain();
    log("replaced".to_string());
    click(&b);
    let mut all = Vec::new();
    all.push(button("listed"));
    all.push(plain());
    let taken = all.remove(0);
    click(&taken);
    drop(taken);
    log("removed".to_string());
    let _ = early(true);
    let _ = early(false);
    more();
    threaded();
    once();
    connected();
    several();
    LOG.with(|l| l.borrow().clone())
}

fn shared() -> std::sync::Arc<dyn Fn(u32) -> usize> {
    let held = Noisy("shared");
    std::sync::Arc::new(move |x| { let own = &held; own.0.len() + x as usize })
}

fn more() {
    let mut b = button("field");
    b.on_click = plain().on_click;
    log("field replaced".to_string());
    click(&b);
    let listed = vec![button("one"), button("two")];
    log(format!("{}", listed.len()));
    drop(listed);
    let kept = {
        let made = shared();
        made.clone()
    };
    log(format!("kept {}", kept(1)));
    drop(kept);
    log("gone".to_string());
}

fn threaded() {
    let held = Noisy("threaded");
    let made: Box<dyn Fn(u32) -> usize + Send> = Box::new(move |x| { let own = &held; own.0.len() + x as usize });
    let said = std::thread::spawn(move || {
        let n = made(2);
        drop(made);
        format!("in thread {n}")
    })
    .join()
    .unwrap();
    log(said);
}

fn job(name: &'static str) -> Box<dyn FnOnce() -> u64> {
    let held = Noisy(name);
    Box::new(move || {
        let own = held;
        log(format!("run {}", own.0));
        own.0.len() as u64
    })
}

fn reader(name: &'static str) -> Box<dyn FnOnce() -> u64> {
    let held = Noisy(name);
    Box::new(move || { let own = &held; own.0.len() as u64 })
}

fn once() {
    let a = job("ran");
    let n = a();
    log(format!("got {n}"));
    let b = reader("read");
    log(format!("got {}", b()));
    {
        let _unused = job("never");
        log("not called".to_string());
    }
    let mut queue = vec![job("queued"), job("dropped")];
    let first = queue.remove(0);
    first();
    drop(queue);
    log("done".to_string());
}

type Job = Box<dyn FnOnce(u8, u8, u8) -> u32>;

// Variants that hold several values with nothing to drop, beside one that holds a value with drop work.
fn several() {
    let (a, b, c) = (1u32, 2u32, 3u32);
    let owned = Noisy("several");
    let jobs: Vec<Job> = vec![
        Box::new(move |x, _, _| a + b + x as u32),
        Box::new(move |_, y, _| a + b + c + y as u32),
        Box::new(move |_, _, z| { let own = owned; own.0.len() as u32 + z as u32 }),
    ];
    for job in jobs {
        log(format!("{}", job(1, 2, 3)));
    }
    let (a, b) = (4u32, 5u32);
    let never: Job = Box::new(move |_, _, _| a * b);
    drop(never);
    log("done".to_string());
}

fn connect<F: Fn(u32, u8) -> usize + 'static>(all: &mut Vec<Box<dyn Fn(u32, u8) -> usize>>, f: F) {
    all.push(Box::new(f));
}

fn connected() {
    let mut all = Vec::new();
    let held = Noisy("connected");
    connect(&mut all, move |x, y| { let own = &held; own.0.len() + x as usize + y as usize });
    log(format!("{}", (all[0])(1, 2)));
    all.clear();
    log("cleared".to_string());
}
