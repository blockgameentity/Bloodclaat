//! A field of a struct a body declares, reached through one map entry and written through another.
use std::collections::HashMap;

pub fn run() -> String {
    #[derive(Default)]
    struct Role {
        kinds: HashMap<u16, (f64, u64)>,
        total: f64,
    }
    let mut by_role: HashMap<&str, Role> = HashMap::new();
    for (role, fam, c) in [("a", 1u16, 2u64), ("b", 2, 3), ("a", 1, 5)] {
        by_role.entry(role).or_default().kinds.entry(fam).or_default().1 += c;
        by_role.entry(role).or_default().kinds.entry(fam).or_default().0 += c as f64;
        by_role.entry(role).or_default().total += 1.0;
    }
    let a = &by_role["a"];
    format!("{:?} {} {}\n", a.kinds.get(&1), a.total, by_role["b"].total)
}
