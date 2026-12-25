struct Regs {
    cntl: u32,
}

impl Regs {
    fn vector(&self, n: u32) -> Option<u64> {
        let mut vectors = [(1u32, None), (2, Some(0u64)), (4, Some(4))].into_iter().filter(|(bit, _)| self.cntl & bit != 0);
        vectors.nth((n as usize).checked_sub(1)?)?.1
    }
}

fn widest(own: &[u64], implicit: &[u64], all: bool) -> u64 {
    let kept = |r: &&u64| all || **r % 2 == 0;
    let reads = own.iter().chain(implicit.iter().filter(kept));
    reads.map(|r| r * 3).max().unwrap_or_default()
}

fn main() {
    for cntl in [0, 3, 6, 7] {
        let regs = Regs { cntl };
        println!("{:?} {:?} {:?}", regs.vector(0), regs.vector(2), regs.vector(3));
    }
    println!("{} {}", widest(&[1, 5], &[7, 8, 9], false), widest(&[1], &[7, 9], true));
}
