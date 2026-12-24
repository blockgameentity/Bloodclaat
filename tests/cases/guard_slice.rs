const WIDE: [&str; 2] = ["add", "mul"];

fn listed(list: &[&str], name: &str) -> bool {
    list.contains(&name)
}

fn size(name: &str, extra: &Vec<&str>) -> u64 {
    match name {
        _ if name.is_empty() => 0,
        _ if listed(&WIDE, name) => 2,
        _ if listed(extra, name) => 3,
        n if WIDE.len() > 1 && n.ends_with("x") => 4,
        _ => 1,
    }
}

fn main() {
    let extra = vec!["sub"];
    for name in ["", "add", "sub", "maddx", "nop"] {
        println!("{} {}", name, size(name, &extra));
    }
}
