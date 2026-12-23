// A method that changes a value nothing keeps, as `pop` on a `Vec` a call returns, in a
// condition and elsewhere.
fn pick(log: &mut Vec<String>, n: u32) -> Vec<u32> {
    log.push(format!("pick {n}"));
    vec![n, n + 1]
}

fn maybe(n: u32) -> Option<u32> {
    Some(n)
}

fn both(a: usize, b: Option<u32>) -> u32 {
    a as u32 * 100 + b.unwrap_or(0)
}

pub fn run() -> String {
    let mut log: Vec<String> = Vec::new();
    let mut out = String::new();
    for n in 0..4u32 {
        if n % 2 == 1 && let Some(last) = pick(&mut log, n).pop() {
            out.push_str(&format!("{last} "));
        }
    }
    if let Some(last) = pick(&mut log, 7).pop() {
        out.push_str(&format!("{last} "));
    }
    while let Some(x) = pick(&mut log, 9).pop() {
        out.push_str(&format!("{x} "));
        break;
    }
    let a = pick(&mut log, 1).pop();
    let b = match pick(&mut log, 2).pop() {
        Some(v) => v,
        None => 0,
    };
    let taken = maybe(5).take();
    if maybe(6).take().is_some() && pick(&mut log, 3).pop() == Some(4) {
        out.push_str("yes ");
    }
    let c = pick(&mut log, 5).pop().unwrap_or(0) + 1;
    let d = both(pick(&mut log, 11).len(), pick(&mut log, 12).pop());
    format!("{out}{a:?} {b} {taken:?} {c} {d} {log:?}")
}
