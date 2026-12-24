use bitvec::prelude::*;

struct Region {
    committed: BitVec,
}

impl Region {
    fn commit(&mut self, from: usize, to: usize) {
        for page in from..to {
            self.committed.set(page, true);
        }
    }

    fn run_from(&self, page: usize) -> usize {
        let mut end = page;
        while end < self.committed.len() && self.committed[end] == self.committed[page] {
            end += 1;
        }
        end - page
    }
}

fn shown(bits: &BitVec) -> String {
    (0..bits.len()).map(|i| if bits[i] { '1' } else { '0' }).collect()
}

fn main() {
    let mut region = Region { committed: bitvec![0; 200] };
    region.commit(3, 70);
    region.commit(130, 131);
    println!("{} {} {}", region.run_from(0), region.run_from(3), region.run_from(70));
    let bits = &mut region.committed;
    println!("{} {:?} {:?}", bits.count_ones(), bits.first_one(), bits.first_zero());
    println!("{} {} {}", bits.any(), bits.all(), bits.not_any());
    let kept = bits.clone();
    bits.fill(true);
    println!("{} {} {:?}", bits.all(), bits.count_ones(), bits.first_zero());
    println!("{}", kept.count_ones());
    let again = kept.clone();
    println!("{} {} {}", again == kept, again != region.committed, kept == region.committed);

    let mut small: BitVec = BitVec::new();
    println!("{} {:?}", small.is_empty(), small.pop());
    small.push(true);
    small.push(false);
    small.push(true);
    println!("{} {:?} {}", shown(&small), small.pop(), shown(&small));
    small.resize(70, true);
    println!("{} {}", small.len(), small.count_ones());
    small.truncate(65);
    println!("{} {:?}", small.count_ones(), small.first_zero());
    small.resize(3, false);
    println!("{}", shown(&small));
    small.clear();
    println!("{} {}", small.len(), small.any());
    let mut full = BitVec::<usize, Lsb0>::repeat(true, 128);
    full.set(127, false);
    println!("{} {:?}", full.count_ones(), full.first_zero());
    full.truncate(100);
    println!("{} {:?}", full.len(), full.get(100));
    let past = full.len();
    println!("{}", full[past]);
}
