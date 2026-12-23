// A `let` after `&&` whose value takes statements of its own binds into the branch,
// and runs only when what stands before it held.
struct Thread {
    name: String,
    at: u32,
}

fn pick(log: &mut Vec<String>, n: u32) -> Vec<u32> {
    log.push(format!("pick {n}"));
    vec![n, n + 1]
}

pub fn run() -> String {
    let mut log: Vec<String> = Vec::new();
    let mut out = String::new();
    let threads = vec![
        Thread { name: "main".to_string(), at: 1 },
        Thread { name: "gpu".to_string(), at: 2 },
    ];
    for line in ["at main 0x10", "at gpu", "no", ""] {
        if line.starts_with("at")
            && let Some(frame) = line.split_whitespace().nth(1)
            && let Some(t) = threads.iter().find(|t| t.name == frame)
        {
            out.push_str(&format!("{frame}:{} ", t.at));
        } else {
            out.push_str("- ");
        }
    }
    for n in 0..4u32 {
        if n % 2 == 1 && let Some(last) = pick(&mut log, n).into_iter().map(|v| v * 2).next() {
            out.push_str(&format!("{last} "));
        }
    }
    if let Some(a) = threads.first()
        && let Some(b) = pick(&mut log, a.at).into_iter().filter(|&v| v > 1).map(|v| v * 3).next()
    {
        out.push_str(&format!("{} {b}", a.name));
    }
    format!("{out} {log:?}")
}
