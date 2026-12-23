use std::fmt::Write;

fn note(log: &mut Vec<u32>, v: u32) -> bool {
    log.push(v);
    v % 2 == 0
}

fn pick(log: &mut Vec<u32>, x: Option<u32>) -> u32 {
    match x {
        Some(n) if note(log, n) => n * 10,
        Some(n) if note(log, n + 1) => n * 100,
        Some(n) => n,
        None => 0,
    }
}

struct Word {
    text: String,
    at: u32,
}

fn pair(log: &mut Vec<u32>, a: u32, w: Option<Word>) -> String {
    match (a, w) {
        (0, None) => "none".to_string(),
        (n @ 1..=3, Some(Word { ref text, at })) if note(log, n + at) => format!("low {text}"),
        (_, Some(w)) | (7, Some(w)) if note(log, w.at) => w.text.clone(),
        (7, _) | (_, None) => "seven or none".to_string(),
        (n, Some(_)) => n.to_string(),
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut log = Vec::new();
    for x in [Some(2), Some(3), None] {
        writeln!(out, "{}", pick(&mut log, x)).unwrap();
    }
    for (a, at) in [(0, None), (2, Some(2)), (2, Some(3)), (7, Some(5)), (7, Some(4)), (7, None), (9, Some(1))] {
        let w = at.map(|at| Word { text: "w".to_string(), at });
        writeln!(out, "{}", pair(&mut log, a, w)).unwrap();
    }
    let mut count = 0u32;
    let v = match 5u32 {
        n if { count += 1; n > 9 } => 1,
        n if { count += 1; n > 3 } => 2,
        _ => 3,
    };
    let hit = matches!(Some(v), Some(n) if { count += n; n > 1 });
    writeln!(out, "{v} {count} {hit} {log:?}").unwrap();
    out
}
