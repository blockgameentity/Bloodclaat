use std::fmt::Write;

struct Info {
    seen: u32,
}

struct Reader {
    info: Option<Info>,
    lits: Option<Vec<u32>>,
    slots: Vec<u32>,
    total: u32,
}

impl Reader {
    fn bump(&mut self, by: u32) -> u32 {
        let info = self.info.as_mut().unwrap();
        info.seen += by;
        self.total += info.seen;
        info.seen
    }

    fn push(&mut self, n: u32) {
        let lits = match self.lits {
            None => return,
            Some(ref mut lits) => lits,
        };
        if n > 5 {
            return;
        }
        lits.push(n);
    }

    fn slot(&mut self, i: usize) {
        let slot = self.slots.get_mut(i).expect("in range");
        *slot += 10;
        let again = unsafe { self.slots.get_unchecked_mut(i) };
        *again += 1;
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut r = Reader { info: Some(Info { seen: 1 }), lits: Some(vec![]), slots: vec![0, 1, 2], total: 0 };
    for n in [3, 9, 4] {
        let seen = r.bump(n);
        r.push(n);
        r.slot((n % 3) as usize);
        writeln!(out, "{seen} {} {:?} {:?}", r.total, r.lits, r.slots).unwrap();
    }
    r.lits = None;
    r.push(1);
    writeln!(out, "{:?} {}", r.lits, r.info.unwrap().seen).unwrap();
    out
}
