// A side of a chain that a closure kept in a local filters, where the closure runs the program.
struct Inst { writes: Vec<u32>, reads: Vec<(u32, u32)>, src: usize }
impl Inst {
    fn write(&self, r: u32) -> Option<u32> { self.writes.iter().copied().find(|w| *w == r) }
    fn class(&self, v: u32) -> u32 { v * 2 }
    fn read_class(&self, exec: u32) -> u32 {
        let (own, implicit) = self.reads.split_at(self.src);
        let kept = |r: &&(u32, u32)| exec == 1 || self.write(r.0).is_none();
        let reads = own.iter().chain(implicit.iter().filter(kept));
        reads.map(|r| self.class(r.1)).max().unwrap_or_default()
    }
}
fn main() {
    let i = Inst { writes: vec![3], reads: vec![(1, 4), (3, 9), (5, 2), (3, 30)], src: 1 };
    println!("{} {}", i.read_class(0), i.read_class(1));
}
