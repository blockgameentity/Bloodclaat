// A static struct with a `fn` field given a closure that captures nothing, as rustls' KxGroup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Group { X, P }

struct Kx { name: Group, valid: fn(&[u8]) -> bool, more: &'static [u8] }

pub trait Kind: Send + Sync {
    fn name(&self) -> Group;
    fn start(&self, peer: &[u8]) -> Result<Started, String>;
}

pub struct Started { valid: fn(&[u8]) -> bool, group: Group }

impl Started {
    fn done(self, peer: &[u8]) -> Result<usize, String> {
        if !(self.valid)(peer) { return Err(format!("bad point for {:?}", self.group)); }
        Ok(peer.len())
    }
}

impl Kind for Kx {
    fn name(&self) -> Group { self.name }
    fn start(&self, peer: &[u8]) -> Result<Started, String> {
        if peer.len() < self.more.len() { return Err("short".into()); }
        Ok(Started { valid: self.valid, group: self.name })
    }
}

fn uncompressed(point: &[u8]) -> bool { matches!(point.first(), Some(0x04)) }

pub static X: &dyn Kind = &Kx { name: Group::X, valid: |point: &[u8]| point.len() == 3, more: &[1] };
pub static P: &dyn Kind = &Kx { name: Group::P, valid: uncompressed, more: &[1, 2] };
pub static ALL: &[&dyn Kind] = &[X, P];

pub fn run() -> String {
    let mut out = String::new();
    for k in ALL {
        for peer in [&[4u8, 5, 6][..], &[4], &[9, 9, 9], &[4, 4]] {
            out += &format!("{:?} {:?}; ", k.name(), k.start(peer).and_then(|s| s.done(peer)));
        }
    }
    out
}
