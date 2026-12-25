// A slice that is empty in one branch and a table's own in another, as regex's
// `SimpleCaseFolder::mapping`: Blood returns no empty list.
struct Folder {
    table: Vec<(u32, Vec<u32>)>,
    next: usize,
}

impl Folder {
    fn mapping(&mut self, c: u32) -> &[u32] {
        if self.next >= self.table.len() {
            return &[];
        }
        let (k, ref v) = self.table[self.next];
        if k == c {
            self.next += 1;
            return v;
        }
        &[]
    }
}

fn rest(v: &[u8], stop: bool) -> &[u8] {
    if stop {
        return &[];
    }
    &v[1..]
}


fn main() {
    let mut f = Folder { table: vec![(1, vec![10, 11]), (3, vec![30])], next: 0 };
    for c in 0..6 {
        let found = f.mapping(c);
        println!("{c} {} {:?}", found.len(), found);
    }
    let v = vec![1u8, 2, 3];
    println!("{:?} {:?}", rest(&v, false), rest(&v, true));
}
