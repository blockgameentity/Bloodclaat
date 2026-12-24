const FIXED: [u16; 3] = [1, 2, 3];
static TABLE: [u16; 2] = [7, 8];

#[derive(Clone, Copy)]
enum Which {
    Fixed,
    Own,
    Tail,
}

struct State {
    which: Which,
    codes: Vec<u16>,
}

impl State {
    fn pick(&self) -> &[u16] {
        match self.which {
            Which::Fixed => &FIXED,
            Which::Own => &self.codes,
            Which::Tail => &TABLE[1..],
        }
    }

    fn at(&self, i: usize) -> u16 {
        self.pick()[i]
    }
}

fn lasting() -> &'static [u16] {
    &TABLE
}

fn either(f: bool) -> &'static [u16] {
    if f {
        return &FIXED;
    }
    &TABLE
}

pub fn run() -> String {
    let mut s = State { which: Which::Fixed, codes: vec![9] };
    let mut out = format!("{}", s.at(1));
    s.which = Which::Own;
    out.push_str(&format!(" {}", s.at(0)));
    s.which = Which::Tail;
    out.push_str(&format!(" {}", s.at(0)));
    s.codes.push(4);
    s.which = Which::Own;
    let n = s.pick().iter().map(|x| *x as u32).sum::<u32>();
    format!("{out} {n} {} {} {}", lasting()[1], either(true)[2], either(false).len())
}
