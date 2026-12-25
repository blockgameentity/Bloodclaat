mod tables {
    pub const BY_NAME: &'static [(&'static str, &'static [(char, char)])] = &[("Digit", DIGIT), ("Lower", LOWER)];
    pub const DIGIT: &'static [(char, char)] = &[('0', '9'), ('a', 'f')];
    pub const LOWER: &'static [(char, char)] = &[('a', 'z')];
}

fn held(name: &str, c: char) -> Option<bool> {
    let at = tables::BY_NAME.binary_search_by(|probe| probe.0.cmp(name)).ok()?;
    Some(tables::BY_NAME[at].1.iter().any(|&(lo, hi)| lo <= c && c <= hi))
}

fn main() {
    for name in ["Digit", "Lower", "Space"] {
        println!("{:?} {:?}", held(name, 'b'), held(name, '7'));
    }
    println!("{} {}", tables::DIGIT.len(), tables::BY_NAME[1].1.len());
}
