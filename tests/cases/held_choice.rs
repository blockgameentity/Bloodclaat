use std::fmt::Write;

#[derive(Clone, Copy)]
enum Target {
    Low,
    High,
    Total,
}

struct Sums {
    raw: [[u32; 3]; 2],
    names: Vec<String>,
    total: u32,
}

fn read(targets: &[Target]) -> ([[u32; 3]; 2], u32) {
    let mut raw = [[0u32; 3]; 2];
    let mut d = 0u32;
    let i = targets.len() % 3;
    for (n, target) in targets.iter().enumerate() {
        let slot = match *target {
            Target::Low => &mut raw[0][1],
            Target::High => &mut raw[1][i],
            Target::Total => &mut d,
        };
        for bit in 0..n {
            *slot |= 1 << bit;
        }
    }
    (raw, d)
}

impl Sums {
    fn add(&mut self, first: bool, by: u32) {
        let at = if first { &mut self.total } else if by > 3 { &mut self.raw[0][0] } else { &mut self.raw[1][2] };
        *at += by;
        if *at > 10 {
            return;
        }
        bump(at);
    }

    fn rename(&mut self, last: bool) {
        let name = match last {
            true => &mut self.names[1],
            false => &mut self.names[0],
        };
        name.push('!');
    }
}

fn bump(x: &mut u32) {
    *x += 1;
}

pub fn run() -> String {
    let mut out = String::new();
    let targets = [Target::Low, Target::High, Target::Total, Target::Low, Target::High, Target::Total];
    writeln!(out, "{:?}", read(&targets)).unwrap();
    let mut s = Sums { raw: [[0; 3]; 2], names: vec!["a".to_string(), "b".to_string()], total: 0 };
    for (n, by) in [2, 5, 3, 20].into_iter().enumerate() {
        s.add(n % 2 == 0, by);
        s.rename(n > 1);
        writeln!(out, "{} {:?} {:?}", s.total, s.raw, s.names).unwrap();
    }
    out
}
