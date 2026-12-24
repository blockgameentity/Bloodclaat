static LOG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn note(what: &str, x: u32) -> u32 {
    LOG.lock().unwrap().push_str(&format!("{what}{x} "));
    x
}

pub fn run() -> String {
    let base = 10u32;
    let mut out = String::new();
    let mut seen = 0u32;
    {
        let mut it = (1u32..9).map(|x| x * 2 + base).filter(|x| *x > 12).enumerate().take(3);
        let mut next = || {
            seen += 1;
            it.next()
        };
        while let Some((i, x)) = next() {
            out += &format!("{i}:{x} ");
        }
        out += &format!("| {seen}\n");
    }
    let words = vec!["a".to_string(), "bb".to_string(), "ccc".to_string(), "d".to_string()];
    let mut lengths = words.iter().map(|w| w.len()).skip_while(|n| *n < 2).step_by(2);
    let first = lengths.next();
    let second = lengths.next();
    out += &format!("{first:?} {second:?} {:?}\n", lengths.next());
    {
        let mut it = (1u32..8).map(|x| note("m", x)).filter(|x| note("f", *x) % 2 == 1).enumerate();
        for (i, x) in it.by_ref().take(2) {
            note("got", i as u32 * 10 + x);
        }
        let after = it.next();
        out += &format!("{after:?} {:?} {:?}\n", it.next(), it.next());
    }
    out += &LOG.lock().unwrap();
    out
}
