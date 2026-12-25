use std::sync::{Arc, Mutex};

fn host<R: Send + 'static>(body: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    let result = Arc::new(Mutex::new(None));
    let slot = Arc::clone(&result);
    let spawner = std::thread::spawn(move || {
        *slot.lock().unwrap() = Some(body());
    });
    spawner.join().unwrap();
    result.lock().unwrap().take()
}

fn main() {
    let names = vec![String::from("a"), String::from("b")];
    let got = host(move || names.join("+"));
    println!("{got:?}");
    let shared = Arc::new(Mutex::new(Some(7u32)));
    let taken = Arc::clone(&shared);
    println!("{:?}", host(move || taken.lock().unwrap().take()));
}
