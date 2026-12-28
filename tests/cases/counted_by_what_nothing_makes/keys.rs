use std::sync::{Arc, Mutex};

pub trait Key: Send + Sync {
    fn choose(&self, offered: &[u16]) -> Option<u16>;
}

pub trait Tickets: Send + Sync {
    fn enabled(&self) -> bool;
    fn encrypt(&self, plain: &[u8]) -> Option<Vec<u8>>;
}

/// Memory to give back.
pub struct Pair {
    at: usize,
}

impl Drop for Pair {
    fn drop(&mut self) {
        println!("free {}", self.at);
    }
}

pub struct Native {
    pair: Arc<Pair>,
}

impl Key for Native {
    fn choose(&self, offered: &[u16]) -> Option<u16> {
        offered.get(self.pair.at).copied()
    }
}

/// Copies of it would each count for themselves.
pub struct Rotating {
    made: Mutex<u8>,
}

impl Tickets for Rotating {
    fn enabled(&self) -> bool {
        true
    }

    fn encrypt(&self, plain: &[u8]) -> Option<Vec<u8>> {
        let mut made = self.made.lock().unwrap();
        *made += 1;
        Some(plain.iter().map(|b| b ^ *made).collect())
    }
}

pub struct Certified {
    pub chain: Vec<u8>,
    pub key: Arc<dyn Key>,
}

pub struct Config {
    pub tickets: Arc<dyn Tickets>,
    pub certified: Option<Arc<Certified>>,
}

impl Config {
    pub fn native(at: usize) -> Config {
        let certified = Certified { chain: vec![1, 2], key: Arc::new(Native { pair: Arc::new(Pair { at }) }) };
        Config { tickets: Arc::new(Rotating { made: Mutex::new(0) }), certified: Some(Arc::new(certified)) }
    }

    fn resolve(&self) -> Option<Arc<Certified>> {
        self.certified.clone()
    }

    fn answer(&self, offered: &[u16]) -> String {
        if let Some(certified) = self.resolve() {
            if let Some(scheme) = certified.key.choose(offered) {
                return format!("{scheme} with {} bytes", certified.chain.len());
            }
        }
        let stateless = self.tickets.enabled();
        if stateless {
            let Some(ticket) = self.tickets.encrypt(&[1]) else {
                return "no ticket".to_string();
            };
            return format!("ticket {ticket:?}");
        }
        "nothing".to_string()
    }
}

pub fn answer(config: Option<&Config>, offered: &[u16]) -> String {
    match config {
        Some(config) => config.answer(offered),
        None => format!("no config for {offered:?}"),
    }
}
