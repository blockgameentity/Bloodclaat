fn one(x: &mut impl Iterator<Item = u32>) -> u32 {
    x.next().unwrap_or(0)
}

fn two<I: Iterator<Item = u32>>(x: &mut I) -> u32 {
    let a = one(x);
    let b = x.next().unwrap_or(0);
    a * 100 + b
}

pub fn run() -> String {
    let v = vec![1u32, 2, 3, 4, 5, 6];
    let by = 10;
    let mut log = String::new();
    let mut chain = v.iter().map(|x| x * by);
    let first = two(&mut chain);
    let next = chain.next();
    let third = one(&mut chain);
    let mut rest = Vec::new();
    for x in chain {
        rest.push(x);
    }
    let mut plain = v.iter().copied();
    let both = two(&mut plain);
    log.push_str(&format!("{first} {next:?} {third} {rest:?} {both} {:?}", plain.next()));
    log
}
