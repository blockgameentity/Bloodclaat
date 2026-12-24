struct Table {
    at: *mut u32,
    len: usize,
}

struct Seen<'a> {
    words: &'a [u32],
}

impl Table {
    fn new(n: u32) -> Table {
        let len = n as usize;
        let layout = unsafe { std::alloc::Layout::from_size_align_unchecked(len * 4, 4) };
        let at = unsafe { std::alloc::alloc(layout) } as *mut u32;
        for i in 0..len {
            unsafe { at.add(i).write(i as u32 * 3 + 1) };
        }
        Table { at, len }
    }

    fn words(&self) -> &[u32] {
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }

    fn seen(&self) -> Seen<'_> {
        Seen { words: self.words() }
    }
}

fn sum(xs: &[u32]) -> u32 {
    let mut total = 0;
    for x in xs {
        total += x;
    }
    total
}

fn main() {
    let t = Table::new(6);
    let w = t.words();
    println!("{} {} {}", w.len(), w[0], w[5]);
    println!("{}", sum(t.words()));
    println!("{:?}", &t.words()[4..]);
    let s = t.seen();
    println!("{} {}", sum(s.words), s.words.len());
    let kept = t.words().to_vec();
    println!("{:?}", kept);
    unsafe { t.at.add(1).write(100) };
    println!("{:?}", t.words());
}
