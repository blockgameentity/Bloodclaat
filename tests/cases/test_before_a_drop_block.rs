use std::sync::Mutex;

enum Owner {
    Unlocked,
    Writing(u32),
}

struct State {
    owner: Owner,
    starved: bool,
}

static STATE: Mutex<State> = Mutex::new(State { owner: Owner::Unlocked, starved: true });

fn wake() -> bool {
    let state = STATE.lock().unwrap();
    let wake = state.starved && matches!(state.owner, Owner::Unlocked);
    drop(state);
    wake
}

fn main() {
    println!("{}", wake());
    STATE.lock().unwrap().owner = Owner::Writing(1);
    println!("{}", wake());
}
