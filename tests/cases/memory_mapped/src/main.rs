// Anonymous memory mapped by `memmap2`: written as a slice, addressed, measured, and made read-only.
//@ gaps-in: libc
use memmap2::MmapMut;

struct Stubs { memory: MmapMut, used: usize }

impl Stubs {
    fn new(count: usize) -> std::io::Result<Stubs> {
        let memory = MmapMut::map_anon((count * 32).next_multiple_of(4096))?;
        let start = memory.as_ptr() as usize;
        println!("{} {}", start % 4096, memory.len());
        Ok(Stubs { memory, used: 0 })
    }
    fn emit(&mut self, value: u64) -> Result<usize, String> {
        if self.used + 32 > self.memory.len() { return Err("full".to_string()); }
        let mut code = [0xCCu8; 32];
        code[2..10].copy_from_slice(&value.to_le_bytes());
        self.memory[self.used..self.used + 32].copy_from_slice(&code);
        let at = self.memory.as_ptr() as usize + self.used;
        self.used += 32;
        Ok(at)
    }
}

fn main() {
    let mut stubs = Stubs::new(3).unwrap();
    let first = stubs.emit(0x1122_3344).unwrap();
    let second = stubs.emit(77).unwrap();
    println!("{} {}", second - first, unsafe { *((second + 2) as *const u8) });
    println!("{:x?}", &stubs.memory[..12]);
    let mut block = match MmapMut::map_anon(4096) { Ok(m) => m, Err(e) => { println!("{e}"); return; } };
    let start = block.as_ptr() as usize;
    let mut used = 0;
    for part in [vec![1u8, 2, 3], vec![9; 20]] {
        block[used..used + part.len()].copy_from_slice(&part);
        used = (used + part.len()).next_multiple_of(16);
    }
    block[5] = 6;
    match block.make_read_only() {
        Ok(kept) => {
            println!("{} {:?} {}", kept.as_ptr() as usize == start, &kept[..8], kept[35]);
            std::mem::forget(kept);
        }
        Err(e) => println!("{e}"),
    }
    println!("{}", unsafe { *((start + 16) as *const u8) });
}
