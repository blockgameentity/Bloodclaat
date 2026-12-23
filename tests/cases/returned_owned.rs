//! Returned closures that keep what they were made from by value: the parser combinator shape.

fn tag(want: String) -> impl Fn(&str) -> Option<String> {
    move |input| input.starts_with(&want).then(|| input[want.len()..].to_string())
}

fn after<T: Clone + PartialEq>(mark: T) -> impl Fn(&[T]) -> usize {
    move |items| {
        let mut n = 0;
        for x in items {
            n += 1;
            if *x == mark {
                return n;
            }
        }
        0
    }
}

fn made(log: &mut Vec<u32>, v: u32) -> String {
    log.push(v);
    "a".repeat(v as usize)
}

fn run_with(f: impl Fn(&str) -> Option<String>, input: &str) -> Option<String> {
    f(input)
}

pub fn run() -> String {
    let mut log = Vec::new();
    let direct = tag("ab".to_string())("abcd");
    let computed = tag(made(&mut log, 2))("aaz");
    let word = String::from("x");
    let held = tag(word);
    let first = held("xy");
    let second = run_with(&held, "zz");
    let passed = run_with(tag("q".to_string()), "qr");
    let at = after(3u32)(&[1, 2, 3, 4]);
    let name = after("b".to_string());
    let twice = name(&["a".to_string(), "b".to_string()]) + name(&["b".to_string()]);
    format!("{direct:?} {computed:?} {first:?} {second:?} {passed:?} {at} {twice} {log:?}")
}
