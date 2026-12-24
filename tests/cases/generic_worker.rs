//! A generic queue that its own worker thread drains: every holder sees what the others put there.
use std::sync::{Condvar, Mutex, OnceLock};

struct State<P> {
    waiting: Vec<P>,
    done: u64,
    closed: bool,
}

struct Live<P: Send + 'static> {
    state: Mutex<State<P>>,
    wake: Condvar,
    drained: Condvar,
    factor: u64,
}

impl<P: Send + 'static> Live<P> {
    fn new(factor: u64) -> Self {
        Live { state: Mutex::new(State { waiting: Vec::new(), done: 0, closed: false }), wake: Condvar::new(), drained: Condvar::new(), factor }
    }

    fn start(&'static self) {
        std::thread::spawn(move || self.worker());
    }

    fn submit(&self, item: P) {
        self.state.lock().unwrap().waiting.push(item);
        self.wake.notify_one();
    }

    fn worker(&'static self) {
        let mut st = self.state.lock().unwrap();
        loop {
            if let Some(n) = st.waiting.pop() {
                let _ = n;
                st.done += self.factor;
                self.drained.notify_all();
                continue;
            }
            if st.closed {
                return;
            }
            st = self.wake.wait(st).unwrap();
        }
    }

    fn wait(&self, until: u64) -> u64 {
        let mut st = self.state.lock().unwrap();
        while st.done < until {
            st = self.drained.wait(st).unwrap();
        }
        st.done
    }
}

static XQ: OnceLock<Live<u64>> = OnceLock::new();

fn main() {
    let xq = XQ.get_or_init(|| Live::new(13));
    xq.start();
    xq.submit(5);
    xq.submit(8);
    println!("{}", xq.wait(26));
}
