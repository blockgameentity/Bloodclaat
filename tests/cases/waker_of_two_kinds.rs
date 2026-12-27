//! A `Waker` in a program with two kinds of `Wake`: what clones one is a gap that says so.
//@ gap: clone of a Waker, where the program has more than one Wake
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};
use std::thread::Thread;

struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

enum Task {
    Waker(Waker),
    Unparker(Thread),
}

#[derive(Clone, Copy)]
enum TaskRef<'a> {
    Waker(&'a Waker),
    Unparker(&'a Thread),
}

impl TaskRef<'_> {
    fn will_wake(self, other: Self) -> bool {
        match (self, other) {
            (Self::Waker(a), Self::Waker(b)) => a.will_wake(b),
            _ => false,
        }
    }

    fn into_task(self) -> Task {
        match self {
            Self::Waker(waker) => Task::Waker(waker.clone()),
            Self::Unparker(unparker) => Task::Unparker(unparker.clone()),
        }
    }
}

impl Task {
    fn as_task_ref(&self) -> TaskRef<'_> {
        match self {
            Self::Waker(waker) => TaskRef::Waker(waker),
            Self::Unparker(unparker) => TaskRef::Unparker(unparker),
        }
    }

    fn wake(self) {
        match self {
            Self::Waker(waker) => waker.wake(),
            Self::Unparker(unparker) => unparker.unpark(),
        }
    }
}

struct Loud;
impl Wake for Loud {
    fn wake(self: Arc<Self>) {
        println!("loud");
    }
}

fn main() {
    Waker::from(Arc::new(Loud)).wake();
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker = Waker::from(count.clone());
    let task = TaskRef::Waker(&waker).into_task();
    println!("{}", task.as_task_ref().will_wake(TaskRef::Waker(&waker)));
    let here = std::thread::current();
    let other = TaskRef::Unparker(&here).into_task();
    println!("{}", other.as_task_ref().will_wake(task.as_task_ref()));
    task.wake();
    other.wake();
    std::thread::park();
    println!("{}", count.0.load(Ordering::SeqCst));
}
