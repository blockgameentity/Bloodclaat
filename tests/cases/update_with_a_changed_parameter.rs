//! `fetch_update` with a closure whose parameter is `mut`, as futures' `SharedPollState` has.
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

const POLL_ALL: u8 = 0b11;
const WOKEN: u8 = 0b100;

pub struct State {
    state: Arc<AtomicU8>,
}

impl State {
    fn stop(&self, to_poll: u8, woken: bool) -> u8 {
        self.state
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |mut value| {
                let mut next = to_poll;
                value &= POLL_ALL;
                if value != 0 || woken {
                    next |= WOKEN;
                }
                next |= value;
                Some(next)
            })
            .unwrap()
    }
}

fn main() {
    let state = State { state: Arc::new(AtomicU8::new(0b1001)) };
    println!("{}", state.stop(0, false));
    println!("{}", state.stop(2, true));
    println!("{}", state.state.load(Ordering::SeqCst));
    let plain = AtomicU8::new(7);
    let r = plain.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |mut v| {
        v -= 5;
        if v > 1 { Some(v) } else { None }
    });
    println!("{r:?} {}", plain.load(Ordering::SeqCst));
}
