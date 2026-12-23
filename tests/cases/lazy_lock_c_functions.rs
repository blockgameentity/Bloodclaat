// A `LazyLock` static of a map whose values hold C function pointers, which are numbers.
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

struct Call {
    run: extern "C" fn(u32) -> u32,
    at: u32,
}

extern "C" fn double(x: u32) -> u32 {
    x * 2
}

static CALLS: LazyLock<Mutex<HashMap<u32, Arc<Call>>>> = LazyLock::new(Default::default);

pub fn run() -> String {
    CALLS.lock().unwrap().insert(1, Arc::new(Call { run: double, at: 21 }));
    let call = CALLS.lock().unwrap().get(&1).cloned().unwrap();
    format!("{} {}", (call.run)(call.at), CALLS.lock().unwrap().len())
}
