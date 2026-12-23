// A stepped iterator runs its closures as it is stepped.
fn a(line: &str) -> String {
    let mut words = line.split_whitespace();
    let x = words.next().unwrap_or("");
    let y = words.next().unwrap_or("");
    let rest: Vec<&str> = words.collect();
    format!("{x}|{y}|{rest:?}")
}
fn b(line: &str) -> Option<(u32, u32)> {
    let mut d = line.split('-').map(|x| x.parse::<u32>().ok());
    Some((d.next()??, d.next()??))
}
fn c(line: &str) -> usize {
    let mut words = line.split_whitespace();
    let mut n = 0;
    while let Some(w) = words.next() {
        if w == "skip" {
            words.next();
        }
        n += 1;
    }
    n
}
fn d(raw: &str) -> Option<&str> {
    let mut parts = raw.split(':').map(str::trim);
    let target = parts.next()?;
    let len = match parts.next().filter(|s| !s.is_empty()) {
        Some(l) => l,
        None => target,
    };
    Some(len)
}
fn e(v: &[u32]) -> Option<usize> {
    let mut at = v.iter().enumerate().filter(|&(_, &b)| b == 3).map(|(i, _)| i);
    let first = at.next()?;
    at.next().is_none().then_some(first)
}
fn f(line: &str) -> Vec<u32> {
    let mut seen = 0;
    let mut it = line
        .split(',')
        .map(|x| {
            println!("read {x}");
            x.parse::<u32>().unwrap_or(0)
        })
        .filter(|n| *n > 1);
    seen += it.next().unwrap_or(0);
    println!("seen {seen}");
    seen += it.next().unwrap_or(0);
    println!("seen {seen}");
    let mut rest: Vec<u32> = it.collect();
    rest.push(seen);
    rest
}
fn main() {
    println!("{:?}", f("1,2,x,3,4,5"));
    println!("{}", a("one two three four"));
    println!("{:?} {:?}", b("1-2"), b("1-x"));
    println!("{}", c("a skip b c"));
    println!("{:?}", d("ab : cd"));
    println!("{:?} {:?}", e(&[1, 3]), e(&[3, 3]));
}
