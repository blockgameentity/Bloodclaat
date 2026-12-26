//! A module named by a keyword, `r#async`, as flume's: rustc prints the paths of its types so, rustdoc
//! without the `r#`. One keeps a type of a renamed crate whose second parameter is left to its default.

mod r#async {
    use locks1::Mutex as Spinlock;

    #[derive(Debug)]
    pub struct Signal {
        waker: Spinlock<u32>,
        pub stream: bool,
    }

    impl Signal {
        pub fn new(id: u32, stream: bool) -> Self {
            Signal { waker: Spinlock::new(id), stream }
        }

        pub fn fire(&self) -> bool {
            self.waker.get().0 > 1 && self.stream
        }
    }

    pub enum State<T> {
        NotYet(T),
        Queued(Signal),
    }

    impl<T: Copy + Into<u64>> State<T> {
        pub fn weight(&self) -> u64 {
            match self {
                State::NotYet(t) => (*t).into(),
                State::Queued(s) => u64::from(s.waker.get().1) + 100,
            }
        }
    }
}

use r#async::{Signal, State};

fn main() {
    let signal = Signal::new(2, true);
    println!("{} {}", signal.fire(), Signal::new(1, true).fire());
    let states = [State::NotYet(7u32), State::Queued(signal)];
    for s in &states {
        println!("{}", s.weight());
        if let State::Queued(s) = s {
            println!("{}", s.stream);
        }
    }
}
