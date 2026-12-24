#[derive(Clone, Copy)]
struct Scan {
    needle: u8,
    skip: u64,
}

#[derive(Clone, Copy)]
union Kind {
    empty: (),
    one: u8,
    scan: Scan,
}

struct Searcher {
    which: u8,
    kind: Kind,
}

impl Searcher {
    fn find(&self, hay: &[u8]) -> Option<usize> {
        unsafe {
            match self.which {
                0 => {
                    let () = self.kind.empty;
                    Some(0)
                }
                1 => {
                    let n = self.kind.one;
                    hay.iter().position(|b| *b == n)
                }
                _ => {
                    let from = self.kind.scan.skip as usize;
                    let n = self.kind.scan.needle;
                    hay[from..].iter().position(|b| *b == n).map(|at| at + from)
                }
            }
        }
    }
}

pub fn run() -> String {
    let mut s = Searcher { which: 0, kind: Kind { empty: () } };
    let hay = b"banana";
    let mut out = format!("{:?}", s.find(hay));
    s = Searcher { which: 1, kind: Kind { one: b'n' } };
    out.push_str(&format!(" {:?}", s.find(hay)));
    s.which = 2;
    s.kind = Kind { scan: Scan { needle: b'a', skip: 2 } };
    out.push_str(&format!(" {:?}", s.find(hay)));
    s.which = 1;
    s.kind.one = b'b';
    format!("{out} {:?}", s.find(hay))
}
