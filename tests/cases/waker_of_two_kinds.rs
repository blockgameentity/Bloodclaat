//! A program with two kinds of `Wake`: a `Waker` may be of either, or wake nothing, and each ends once, after its last clone.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Wake, Waker};

struct Count {
    name: &'static str,
    woken: AtomicUsize,
}

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        let before = self.woken.fetch_add(1, Ordering::SeqCst);
        println!("{} woken after {before}, held by {}", self.name, Arc::strong_count(&self));
    }
}

impl Drop for Count {
    fn drop(&mut self) {
        println!("{} ends after {}", self.name, self.woken.load(Ordering::SeqCst));
    }
}

/// Has nothing that changes in itself, so only its place tells two of them apart.
struct Told {
    to: Arc<Mutex<Vec<String>>>,
    word: String,
}

impl Wake for Told {
    fn wake(self: Arc<Self>) {
        self.to.lock().unwrap().push(format!("{} taken", self.word));
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.to.lock().unwrap().push(format!("{} lent", self.word));
    }
}

struct Kept {
    waker: Option<Waker>,
}

impl Kept {
    fn keep(&mut self, waker: &Waker) -> bool {
        match &self.waker {
            Some(old) if old.will_wake(waker) => false,
            _ => {
                self.waker = Some(waker.clone());
                true
            }
        }
    }
}

enum Task<'a> {
    Waker(&'a Waker),
    Nobody,
}

impl Task<'_> {
    fn owned(&self) -> Option<Waker> {
        match self {
            Task::Waker(waker) => Some((*waker).clone()),
            Task::Nobody => None,
        }
    }
}

fn main() {
    let told = Arc::new(Mutex::new(Vec::new()));
    let count = Arc::new(Count { name: "first", woken: AtomicUsize::new(0) });
    let first = Waker::from(count.clone());
    let second: Waker = Arc::new(Told { to: told.clone(), word: "one".to_string() }).into();
    let third: Waker = Arc::new(Told { to: told.clone(), word: "one".to_string() }).into();
    println!("held by {}", Arc::strong_count(&count));

    println!("{} {}", first.will_wake(&first.clone()), first.will_wake(&second));
    println!("{} {}", second.will_wake(&second.clone()), second.will_wake(&third));
    println!("{}", Waker::noop().will_wake(Waker::noop()));
    println!("held by {}", Arc::strong_count(&count));

    let mut kept = Kept { waker: None };
    println!("{} {}", kept.keep(&first), kept.keep(&first));
    println!("held by {}", Arc::strong_count(&count));
    println!("{} {}", kept.keep(&second), kept.keep(&third));
    println!("held by {}", Arc::strong_count(&count));

    for waker in [&first, &second, &third, Waker::noop()] {
        waker.wake_by_ref();
        waker.clone().wake();
    }
    if let Some(waker) = kept.waker.take() {
        waker.wake();
    }
    println!("{:?}", told.lock().unwrap());

    let lent = Task::Waker(&first).owned();
    println!("held by {} {}", Arc::strong_count(&count), Task::Nobody.owned().is_none());
    let last = Waker::from(Arc::new(Count { name: "last", woken: AtomicUsize::new(0) }));
    let all = vec![last.clone(), first.clone()];
    drop(last);
    for waker in all {
        waker.wake();
    }
    drop(count);
    drop(first);
    println!("one is left");
    drop(lent);
    println!("{}", Arc::strong_count(&told));
    drop(second);
    println!("{}", Arc::strong_count(&told));
}
