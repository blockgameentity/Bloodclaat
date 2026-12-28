// How long ago a time was is asked in one call, but a time that a call answers is asked for after the clock.
use std::cell::Cell;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn later(asked: &Cell<u32>) -> SystemTime {
    asked.set(asked.get() + 1);
    SystemTime::now() + Duration::from_secs(60)
}

fn stamp() -> Result<u64, std::time::SystemTimeError> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn main() {
    println!("{}", stamp().unwrap() > 1_700_000_000);
    let start = Instant::now();
    println!("{}", Instant::now().duration_since(start) < Duration::from_secs(5));
    let ahead = SystemTime::now() + Duration::from_secs(60);
    println!("{}", SystemTime::now().duration_since(ahead).is_err());
    let asked = Cell::new(0);
    let by = SystemTime::now().duration_since(later(&asked)).unwrap_err().duration();
    println!("{} {}", by.as_secs() >= 59, asked.get());
    // The clock is read ahead of the call it is held against.
    let before = SystemTime::now().duration_since({ std::thread::sleep(Duration::from_millis(5)); SystemTime::now() });
    println!("{}", before.is_err());
    println!("{:?}", ahead.duration_since(UNIX_EPOCH).is_ok());
}
