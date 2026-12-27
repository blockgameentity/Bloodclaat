//! A struct of another crate, which goes by another name here, with a default for its last type parameter, in a
//! field that leaves it out: flume's `Spinlock<Waker>` over spin's `Mutex<T, R = Spin>`.
use latch1::Mutex as Spinlock;
use latch1::{Shared, Whole, Yield};

struct Signal {
    waker: Spinlock<String>,
    plain: Whole<u8>,
    other: Whole<u32, Yield>,
    shared: Shared<u8>,
    stream: bool,
}

fn both(a: &Spinlock<String>, b: &Whole<u32, Yield>) -> u32 {
    a.take() * 10 + b.take()
}

fn main() {
    let s = Signal { waker: Spinlock::new("w".to_string()), plain: Whole::new(3), other: Whole::new(4), shared: Shared::new(Whole::new(5)), stream: true };
    println!("{} {}", both(&s.waker, &s.other), both(&s.waker, &s.other));
    println!("{} {}", s.shared.take(), s.shared.value);
    println!("{} {} {} {}", s.waker.value, s.plain.value, s.other.value, s.stream);
}
