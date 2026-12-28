//! A struct over `&mut self` from a function that may refuse to make it, and is consumed to finish, as
//! an archive library's `PayloadWriter`: what was written before the refusal stays with the owner.
struct Core {
    out: Vec<u8>,
    open: u32,
    tried: u32,
}

struct Payload<'a> {
    core: &'a mut Core,
    written: u64,
}

impl<'a> Payload<'a> {
    fn start(core: &'a mut Core, size: u64) -> Result<Payload<'a>, String> {
        core.begin(size)?;
        Ok(Payload { core, written: 0 })
    }

    fn put(&mut self, b: u8) {
        self.core.out.push(b);
        self.written += 1;
    }

    fn finish(self) -> Result<u64, String> {
        self.core.open -= 1;
        Ok(self.written)
    }
}

impl Core {
    fn begin(&mut self, size: u64) -> Result<(), String> {
        self.tried += 1;
        if size > 4 {
            return Err(String::from("too long"));
        }
        self.open += 1;
        Ok(())
    }

    fn file(&mut self, data: &[u8]) -> Result<u64, String> {
        let mut payload = Payload::start(self, data.len() as u64)?;
        for &b in data {
            payload.put(b);
        }
        payload.finish()
    }
}

fn main() {
    let mut core = Core { out: Vec::new(), open: 0, tried: 0 };
    println!("{:?}", core.file(b"abc"));
    println!("{:?}", core.file(b"too long"));
    println!("{:?} {} {}", core.out, core.open, core.tried);
}
