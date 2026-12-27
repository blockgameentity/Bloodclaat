//! A builder that hands a field on, a shared trait object without drop work, and itself ends with one that has some.
use std::sync::{Arc, Mutex};

trait Clock: Send + Sync {
    fn now(&self) -> u64;
}

struct Fixed(u64);

impl Clock for Fixed {
    fn now(&self) -> u64 {
        self.0
    }
}

struct Noted {
    log: Arc<Mutex<Vec<String>>>,
    name: &'static str,
}

impl Drop for Noted {
    fn drop(&mut self) {
        self.log.lock().unwrap().push(format!("{} ends", self.name));
    }
}

struct First {
    versions: Vec<u16>,
    noted: Noted,
    clock: Arc<dyn Clock>,
}

struct Second {
    versions: Vec<u16>,
    clock: Arc<dyn Clock>,
}

struct Around {
    first: First,
    label: String,
}

impl First {
    fn next(self) -> Second {
        Second { versions: self.versions, clock: self.clock }
    }

    fn asked(self, most: usize) -> Result<(usize, Arc<dyn Clock>), String> {
        if self.versions.len() > most {
            return Err(format!("{} has too many", self.noted.name));
        }
        Ok((self.versions.len(), self.clock))
    }

    fn only(self) -> Option<Arc<dyn Clock>> {
        Some(self.clock)
    }
}

impl Around {
    fn next(self) -> (String, Second) {
        (self.label, Second { versions: self.first.versions, clock: self.first.clock })
    }
}

fn first(log: &Arc<Mutex<Vec<String>>>, name: &'static str) -> First {
    First { versions: vec![3, 4], noted: Noted { log: log.clone(), name }, clock: Arc::new(Fixed(7)) }
}

fn main() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let second = first(&log, "one").next();
    println!("{:?} {} {:?}", second.versions, second.clock.now(), log.lock().unwrap());
    let (n, clock) = first(&log, "two").asked(2).unwrap();
    println!("{n} {} {:?}", clock.now(), log.lock().unwrap());
    println!("{:?} {:?}", first(&log, "three").asked(1).err(), log.lock().unwrap());
    println!("{} {:?}", first(&log, "four").only().unwrap().now(), log.lock().unwrap());
    let (label, second) = Around { first: first(&log, "five"), label: "around".to_string() }.next();
    println!("{label} {:?} {} {:?}", second.versions, second.clock.now(), log.lock().unwrap());
}
