//! Trait methods called on a generic value that a struct or a list lends.
pub trait Machine {
    fn machine(&self) -> u32;
}

#[derive(Debug, Clone, Copy)]
pub struct Header(u32);

impl Machine for Header {
    fn machine(&self) -> u32 {
        self.0 + 1
    }
}

pub struct File<'d, H> {
    header: &'d H,
    all: Vec<H>,
}

impl<'d, H: Machine> File<'d, H> {
    fn read(&self) -> u32 {
        let first = self.header;
        let mut sum = self.header.machine() + first.machine();
        if let Some(h) = self.all.get(0) {
            sum += h.machine();
        }
        for h in &self.all {
            sum += h.machine();
        }
        sum
    }
}

fn both<H: Machine>(a: &H) -> u32 {
    a.machine()
}

pub fn run() -> String {
    let h = Header(4);
    let f = File { header: &h, all: vec![Header(1), Header(2)] };
    format!("{} {}\n", f.read(), both(&h))
}
