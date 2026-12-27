use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker {
    thread: Thread,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.thread.unpark()
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.thread.unpark()
    }
}

/// The program never calls this one, so no `ThreadWaker` is ever made.
pub fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = Box::pin(f);
    let waker = Waker::from(Arc::new(ThreadWaker { thread: thread::current() }));
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut Context::from_waker(&waker)) {
            return v;
        }
        thread::park();
    }
}

/// Whom to wake once there is something.
#[derive(Default)]
pub struct Waiting {
    who: Option<Waker>,
}

impl Waiting {
    pub fn wait(&mut self, waker: &Waker) {
        self.who = Some(waker.clone());
    }

    pub fn wake(&mut self) -> bool {
        match self.who.take() {
            Some(waker) => {
                waker.wake();
                true
            }
            None => false,
        }
    }
}
