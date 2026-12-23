pub struct State {
    pub count: Option<u64>,
    pub names: Option<Vec<u64>>,
    pub slot: Slot,
    pub seen: u64,
}

pub enum Slot {
    Empty,
    Full(u64),
}

fn bump(s: &mut State, stop: bool) -> u64 {
    if let Some(ref mut n) = s.count {
        *n += 10;
        if stop {
            return *n;
        }
        *n += 1;
    }
    if let Some(list) = &mut s.names {
        list.push(list.len() as u64);
    }
    match s.slot {
        Slot::Full(ref mut v) => *v *= 3,
        Slot::Empty => s.slot = Slot::Full(2),
    }
    0
}

fn looped(s: &mut State) {
    for i in 0..3 {
        match &mut s.count {
            Some(n) => {
                *n += 1;
                if i == 1 {
                    continue;
                }
                *n += 100;
            }
            None => break,
        }
        if let Some(n) = s.count {
            s.seen += n;
        }
    }
}

pub fn run() -> String {
    let mut s = State { count: Some(1), names: Some(Vec::new()), slot: Slot::Empty, seen: 0 };
    let a = bump(&mut s, true);
    let b = bump(&mut s, false);
    let c = bump(&mut s, false);
    looped(&mut s);
    let v = match s.slot {
        Slot::Full(v) => v,
        Slot::Empty => 0,
    };
    let len = match &s.names {
        Some(list) => list.len(),
        None => 0,
    };
    format!("{a} {b} {c} {v} {len} {} {}", s.count.unwrap_or(0), s.seen)
}
