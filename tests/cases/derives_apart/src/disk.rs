use serde::{Deserialize, Deserializer};

#[derive(
    Debug,
    Deserialize,
)]
pub struct Config {
    pub path: String,
    pub size: u32,
    pub old: Older,
}

#[derive(Debug)]
pub struct Older(pub u64);

#[derive(Deserialize)]
struct Wire {
    n: u64,
}

impl<'de> Deserialize<'de> for Older {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(Older(Wire::deserialize(from)?.n * 2))
    }
}

pub fn read(text: &str) -> Result<Config, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

pub fn total(all: &[u64]) -> u64 {
    #[derive(Default)]
    struct Tally {
        sum: u64,
    }
    let mut tally = Tally::default();
    for n in all {
        tally.sum += n;
    }
    tally.sum
}
