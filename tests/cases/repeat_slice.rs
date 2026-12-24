fn total(xs: &[u8]) -> u32 {
    xs.iter().map(|x| *x as u32).sum()
}

fn joined(name: &str, xs: &[u8]) -> String {
    format!("{name} {}", total(xs))
}

pub fn run() -> String {
    let mut file = vec![1u8];
    file.extend(joined("PS_y", &[7; 300]).bytes());
    format!("{} {}", total(&file), joined("a", &[3; 4]))
}
