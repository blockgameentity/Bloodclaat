//! A library whose configuration may hold something that makes tickets, as rustls' does.

pub trait Tickets: Send {
    fn lifetime(&self) -> u32;
}

/// The only type that makes tickets. The program never asks for one.
pub struct Rotator(pub u32);

impl Tickets for Rotator {
    fn lifetime(&self) -> u32 {
        self.0 * 2
    }
}

pub struct Config {
    pub name: u32,
    pub tickets: Option<Box<dyn Tickets>>,
}

pub fn plain(name: u32) -> Config {
    Config { name, tickets: None }
}

pub fn rotating(name: u32) -> Config {
    Config { name, tickets: Some(Box::new(Rotator(name))) }
}

pub fn lifetime(of: &Config) -> u32 {
    match &of.tickets {
        Some(t) => t.lifetime(),
        None => of.name + 1,
    }
}
