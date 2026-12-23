fn listed(head: usize, rest: &[usize], tail: Option<usize>) -> Vec<usize> {
    std::iter::once(head).chain(rest.iter().copied()).chain(tail).collect()
}

pub fn run() -> String {
    let words = vec!["a".to_string(), "b".to_string()];
    let all: Vec<String> = std::iter::once("z".to_string()).chain(words.iter().cloned()).collect();
    let n: usize = std::iter::once(&3usize).chain([4usize, 5].iter()).sum();
    let mut seen = 0;
    for x in std::iter::once(9u32) { seen += x; }
    format!("{:?} {} {} {} {:?}", listed(1, &[2, 3], Some(4)), all.join(""), n, seen, listed(7, &[], None))
}
