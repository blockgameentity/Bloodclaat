// A field under `cfg(debug_assertions)`: the types are read with it and the bodies may be built
// without it.
#[derive(Default)]
struct Counters {
    seen: u32,
}

struct State {
    n: u32,
    #[cfg(debug_assertions)]
    counters: Counters,
}

impl State {
    fn new(n: u32) -> Self {
        State {
            n,
            #[cfg(debug_assertions)]
            counters: Counters::default(),
        }
    }
}

fn main() {
    let s = State::new(3);
    println!("{}", s.n);
}
