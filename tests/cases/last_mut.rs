struct Run {
    start: u64,
    len: u64,
}

impl Run {
    fn combine(&mut self, next: u64) -> bool {
        if self.start + self.len == next {
            self.len += 1;
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut out: Vec<Run> = Vec::new();
    for at in [1, 2, 3, 7, 8, 20] {
        if !out.last_mut().is_some_and(|p| p.combine(at)) {
            out.push(Run { start: at, len: 1 });
        }
    }
    for at in [21u64, 30] {
        if let Some(last) = out.last_mut()
            && last.start + last.len == at
        {
            last.len += 1;
        } else {
            out.push(Run { start: at, len: 1 });
        }
    }
    for r in &out {
        println!("{} {}", r.start, r.len);
    }
}
