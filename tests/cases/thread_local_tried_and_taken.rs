//! What a thread keeps is taken out of a `RefCell` in a struct with `try_with`, where the closure leaves by `?` and
//! the whole ends in `.ok()?`, as `FilterState::take_interest` of tracing-subscriber does.
use std::cell::{Cell, RefCell};

#[derive(Clone, Debug)]
enum Kind {
    Never,
    Sometimes,
    Always,
}

#[derive(Clone, Debug)]
struct Interest(Kind);

struct State {
    passes: Cell<u64>,
    interest: RefCell<Option<Interest>>,
}

thread_local! {
    static STATE: State = const { State::new() };
}

impl State {
    const fn new() -> Self {
        Self { passes: Cell::new(0), interest: RefCell::new(None) }
    }

    fn add(&self, interest: Interest) {
        let mut current = self.interest.borrow_mut();
        self.passes.set(self.passes.get() + 1);
        if let Some(current) = current.as_mut() {
            if matches!(current.0, Kind::Always) && !matches!(interest.0, Kind::Always) {
                *current = Interest(Kind::Sometimes);
            }
        } else {
            *current = Some(interest);
        }
    }

    fn take() -> Option<Interest> {
        STATE
            .try_with(|state| {
                state.passes.set(0);
                state.interest.try_borrow_mut().ok()?.take()
            })
            .ok()?
    }

    fn passes() -> Option<u64> {
        STATE.try_with(|state| if state.interest.borrow().is_some() { Some(state.passes.get()) } else { None }).ok()?
    }
}

fn main() {
    println!("{:?} {:?}", State::take(), State::passes());
    STATE.with(|s| s.add(Interest(Kind::Always)));
    println!("{:?}", State::passes());
    STATE.with(|s| s.add(Interest(Kind::Never)));
    println!("{:?}", State::passes());
    println!("{:?} {:?}", State::take(), State::take());
    STATE.with(|s| {
        let held = s.interest.borrow();
        println!("{:?} {}", State::take(), held.is_none());
    });
    STATE.with(|s| s.add(Interest(Kind::Never)));
    let other = std::thread::spawn(|| State::take().is_none()).join().unwrap();
    println!("{other} {:?}", State::take());
}
