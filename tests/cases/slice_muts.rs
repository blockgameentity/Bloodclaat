struct Table {
    cells: Vec<u64>,
    grid: [u64; 3],
}

impl Table {
    fn part(&mut self, i: usize) -> &mut [u64] {
        &mut self.cells[i..i + 2]
    }
    fn method(&mut self) -> &mut [u64] {
        self.cells.as_mut_slice()
    }
    fn again(&mut self) -> &mut [u64] {
        self.method()
    }
    fn grid(&mut self) -> &mut [u64] {
        self.grid.as_mut_slice()
    }
}

struct Buf<'a> {
    b: &'a mut [u8],
    at: usize,
}

impl Buf<'_> {
    fn put(&mut self, x: u8) {
        self.b[self.at] = x;
        self.at += 1;
    }
    fn fill(&mut self, x: u8) {
        for slot in self.b.iter_mut() {
            *slot = x;
        }
    }
}

fn set(s: &mut [u64]) {
    s[0] += 100;
}

fn through(dst: &mut [u8]) {
    let mut out = Buf { b: dst, at: 0 };
    out.put(1);
    out.put(2);
}

fn main() {
    let mut t = Table { cells: vec![0; 4], grid: [0; 3] };
    t.part(1)[0] = 9;
    t.part(0).copy_from_slice(&[4, 5]);
    t.part(0)[1] += 1;
    let r = t.part(2);
    r[1] = 7;
    t.method()[2] = 3;
    t.grid()[1] = 2;
    set(t.method());
    set(t.again());
    t.method().swap(0, 2);
    t.grid().fill(8);
    for x in t.method().iter_mut() {
        *x += 10;
    }
    let mut v = vec![0u8; 3];
    let w = Buf { b: &mut v, at: 0 };
    w.b[0] = 5;
    let mut w = Buf { b: &mut v[1..], at: 0 };
    w.fill(6);
    let mut a = [0u8; 3];
    let w = Buf { b: &mut a, at: 0 };
    w.b[0] = 7;
    let mut e = [0u8; 3];
    through(&mut e);
    set(&mut t.cells);
    println!("{:?} {:?} {:?} {:?} {:?}", t.cells, t.grid, v, a, e);
}
