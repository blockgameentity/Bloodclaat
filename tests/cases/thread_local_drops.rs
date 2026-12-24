// Thread-local values with drop work end with their thread, `main`'s too, the last made first.
use std::cell::RefCell;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Late(u32);

impl Drop for Late {
    fn drop(&mut self) {
        println!("late {}", self.0);
        OTHER.with(|o| println!("late sees {}", o.0));
        println!("itself {}", LATE.try_with(|l| l.0).is_ok());
    }
}

thread_local! {
    static FIRST: Noisy = Noisy("first");
    static SEEN: RefCell<Vec<Noisy>> = const { RefCell::new(Vec::new()) };
    static OTHER: Noisy = Noisy("other");
    static LATE: Late = Late(3);
    static HELD: RefCell<Option<Noisy>> = const { RefCell::new(None) };
}

fn main() {
    let worker = std::thread::spawn(|| {
        LATE.with(|l| println!("thread made late {}", l.0));
        FIRST.with(|f| println!("thread made {}", f.0));
        SEEN.with(|s| s.borrow_mut().push(Noisy("seen in thread")));
        let local = Noisy("thread local variable");
        println!("thread ends with {}", local.0);
        7u32
    });
    println!("joined {}", worker.join().unwrap());

    std::thread::scope(|scope| {
        let scoped = scope.spawn(|| SEEN.with(|s| s.borrow_mut().push(Noisy("seen in scoped"))));
        scoped.join().unwrap();
        println!("scoped joined");
    });

    FIRST.with(|f| println!("main made {}", f.0));
    SEEN.with(|s| s.borrow_mut().push(Noisy("seen in main")));
    SEEN.with(|s| println!("main sees {}", s.borrow().len()));
    HELD.set(Some(Noisy("held first")));
    HELD.set(Some(Noisy("held second")));
    println!("set");
    let old = HELD.replace(Some(Noisy("held third")));
    println!("replaced {}", old.as_ref().map_or("", |n| n.0));
    drop(old);
    let taken = HELD.take();
    println!("took {}", taken.as_ref().map_or("", |n| n.0));
    drop(taken);
    HELD.with_borrow_mut(|h| *h = Some(Noisy("held last")));
    HELD.with_borrow_mut(|h| *h = Some(Noisy("held after")));
    println!("tried {}", FIRST.try_with(|f| f.0).unwrap_or("gone"));
    let local = Noisy("main variable");
    println!("main ends with {}", local.0);
}
