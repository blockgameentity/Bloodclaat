//! A handle struct with a field that may hold a `&mut`, which nothing here ever puts there.
struct Header {
    done: i32,
}

struct State<'a> {
    total: u64,
    head: Option<&'a mut Header>,
}

fn reset(state: &mut State) {
    state.total = 0;
    state.head = None;
}

fn finish(state: &mut State) {
    if let Some(head) = &mut state.head {
        head.done = 1;
    }
    if let Some(head) = state.head.as_mut() {
        head.done += 1;
    }
}

fn main() {
    let state = Box::into_raw(Box::new(State { total: 5, head: None }));
    // SAFETY: a live box, ended last.
    unsafe {
        (*state).total += 1;
        println!("{}", (*state).total);
        reset(&mut *state);
        finish(&mut *state);
        (*state).head = None;
        println!("{} {}", (*state).total, (*state).head.is_some());
        drop(Box::from_raw(state));
    }
}
