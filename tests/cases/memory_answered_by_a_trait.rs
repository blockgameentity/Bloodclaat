//! A trait's method that answers a slice each impl makes from an address: called by the trait, by a type and by a `dyn`.
trait Mem {
    fn bytes(&mut self, offset: u64, len: u64) -> Option<&mut [u8]>;

    fn wipe(&mut self) -> bool {
        let Some(b) = self.bytes(2, 3) else {
            return false;
        };
        b.fill(0);
        b[1] = 77;
        true
    }
}

struct Mirror {
    base: *mut u8,
    size: u64,
}

impl Mem for Mirror {
    fn bytes(&mut self, offset: u64, len: u64) -> Option<&mut [u8]> {
        (offset + len <= self.size).then_some(())?;
        Some(unsafe {
            std::slice::from_raw_parts_mut(self.base.add(offset as usize), len as usize)
        })
    }
}

struct Hosts(Vec<(u64, u64, usize)>);

impl Mem for Hosts {
    fn bytes(&mut self, offset: u64, len: u64) -> Option<&mut [u8]> {
        let region = self
            .0
            .iter()
            .position(|(o, l, _)| offset >= *o && offset + len <= o + l)?;
        let (start, _, p) = self.0[region];
        Some(unsafe {
            std::slice::from_raw_parts_mut((p + (offset - start) as usize) as *mut u8, len as usize)
        })
    }
}

fn count(mem: &mut impl Mem, offset: u64) -> u32 {
    let Some(now) = mem.bytes(offset, 4) else {
        return 0;
    };
    let n = u32::from_le_bytes([now[0], now[1], now[2], now[3]]);
    now.copy_from_slice(&(n + 1).to_le_bytes());
    n
}

fn first(mem: &mut dyn Mem) -> u8 {
    mem.bytes(0, 1).map_or(255, |b| b[0])
}

fn main() {
    let mut memory = [5u32; 6];
    let base = memory.as_mut_ptr().cast::<u8>();
    let show = || {
        println!("{:?}", unsafe {
            std::slice::from_raw_parts(base as *const u8, 12)
        })
    };
    let mut m = Mirror { base, size: 12 };
    println!("{} {}", m.wipe(), count(&mut m, 4));
    show();
    println!("{} {}", count(&mut m, 9), first(&mut m));
    let mut h = Hosts(vec![(0, 4, base as usize), (100, 8, base as usize + 4)]);
    println!("{} {} {}", h.wipe(), count(&mut h, 102), count(&mut h, 105));
    show();
    if let Some(b) = h.bytes(0, 2) {
        b[1] = 200;
    }
    println!("{} {}", first(&mut h), first(&mut Hosts(Vec::new())));
    show();
}
