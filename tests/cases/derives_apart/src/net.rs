use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub enum Kind {
    Fast,
    Slow,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub port: u16,
    pub kind: Kind,
}

#[rustfmt::skip]
#[derive(Deserialize)] struct Only { port: u16 }

pub fn port(text: &str) -> Option<u16> {
    serde_json::from_str::<Only>(text).ok().map(|o| o.port)
}

pub fn read(text: &str) -> Result<Config, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}
