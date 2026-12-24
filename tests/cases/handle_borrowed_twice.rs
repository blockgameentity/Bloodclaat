//@ blood-panics
//! A handle reached while a `&mut` of it is held: undefined in Rust, and Blood stops there.

struct State {
    total: u64,
}

fn add(state: &mut State, more: u64) {
    state.total += more;
}

fn main() {
    let p = Box::into_raw(Box::new(State { total: 5 }));
    // SAFETY: not so while `held` is used after `p` is.
    unsafe {
        let held = &mut *p;
        add(held, 1);
        println!("{}", held.total);
        let seen = (*p).total;
        add(held, seen);
        println!("{}", held.total);
        drop(Box::from_raw(p));
    }
}
