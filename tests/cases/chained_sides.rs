//! `chain` of sides that have no positions of their own.
struct Cfg {
    game: Vec<(u32, u32)>,
    extra: Vec<String>,
}

pub fn run() -> String {
    let cfg = Cfg { game: vec![(1, 2), (3, 4)], extra: vec!["x".to_string(), "y".to_string()] };
    let other = vec![(9, 8)];
    let pass: Vec<u32> = cfg.game.iter().map(|a| a.0).chain(other.iter().map(|a| a.1)).collect();
    let names: Vec<String> = cfg.extra.iter().map(|s| s.clone()).chain(cfg.extra.iter().filter(|_| true).cloned()).collect();
    let mut sum = 0;
    for a in pass.iter().filter(|x| **x > 0).chain(pass.iter().map(|x| x)) {
        sum += a;
    }
    format!("{pass:?} {names:?} {sum}")
}
