// A list of functions in a `static` that nothing ever adds a named function to.
use std::sync::Mutex;

struct Teb {
    exits: u64,
}

static EXIT_HOOKS: Mutex<Vec<fn(&mut Teb)>> = Mutex::new(Vec::new());

#[allow(dead_code)]
fn add_exit_hook(hook: fn(&mut Teb)) {
    EXIT_HOOKS.lock().unwrap().push(hook);
}

fn detach(teb: &mut Teb) -> usize {
    let hooks = EXIT_HOOKS.lock().unwrap().clone();
    for hook in &hooks {
        hook(teb);
    }
    hooks.len()
}

pub fn run() -> String {
    let mut teb = Teb { exits: 7 };
    let n = detach(&mut teb);
    format!("{n} {}", teb.exits)
}
