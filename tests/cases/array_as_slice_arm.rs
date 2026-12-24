//! An array borrowed as a slice in each arm of a `match` and an `if`, beside a part of one.
static FIXED: [u16; 4] = [7, 8, 9, 10];

#[derive(Clone, Copy)]
enum Which {
    Fixed,
    Short,
    Long,
}

struct Tables {
    short: [u16; 2],
    long: [u16; 6],
}

impl Tables {
    fn pick(&self, which: Which) -> usize {
        let table: &[u16] = match which {
            Which::Fixed => &FIXED[..],
            Which::Short => &self.short,
            Which::Long => &self.long,
        };
        table.len() * 100 + table[1] as usize
    }
}

fn main() {
    let tables = Tables { short: [1, 2], long: [3, 4, 5, 6, 7, 8] };
    for which in [Which::Fixed, Which::Short, Which::Long] {
        println!("{}", tables.pick(which));
    }
    let local = [5u8, 6, 7];
    let other = [1u8];
    let chosen: &[u8] = if tables.short[0] == 1 { &local } else { &other };
    println!("{chosen:?}");
}
