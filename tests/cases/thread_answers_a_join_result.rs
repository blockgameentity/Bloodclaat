use std::any::Any;
use std::sync::{Arc, Mutex};

type Joined = Option<Result<Result<u32, String>, Box<dyn Any + Send>>>;

fn host<R: Send + 'static>(body: impl FnOnce() -> R + Send + 'static) -> Result<R, String> {
    let result = Arc::new(Mutex::new(None));
    let slot = Arc::clone(&result);
    let spawner = std::thread::Builder::new()
        .name("title-host".to_string())
        .spawn(move || {
            *slot.lock().unwrap() = Some(body());
        })
        .map_err(|e| e.to_string())?;
    spawner.join().map_err(|_| "panicked".to_string())?;
    let out = result.lock().unwrap().take();
    out.ok_or_else(|| "nothing".to_string())
}

fn main() {
    let worker = std::thread::spawn(|| Ok::<u32, String>(7));
    let taken = Arc::new(Mutex::new(Some(worker)));
    let got: Result<Joined, String> = host(move || taken.lock().unwrap().take().map(|m| m.join()));
    match got {
        Ok(Some(Ok(Ok(n)))) => println!("joined {n}"),
        Ok(Some(_)) => println!("other"),
        Ok(None) => println!("none"),
        Err(why) => println!("{why}"),
    }
}
