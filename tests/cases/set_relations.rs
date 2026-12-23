use std::cell::Cell;
use std::collections::{BTreeSet, HashSet};

thread_local! { static LOCAL: Cell<Option<bool>> = const { Cell::new(None) }; }

fn enabled() -> bool { LOCAL.with(Cell::get).unwrap_or_else(|| true) }

pub fn run() -> String {
    let a: HashSet<u32> = [1, 2].into_iter().collect();
    let b: HashSet<u32> = [1, 2, 3].into_iter().collect();
    let c: BTreeSet<u32> = [1, 9].into_iter().collect();
    let d: BTreeSet<u32> = [1].into_iter().collect();
    let e: BTreeSet<u32> = [4].into_iter().collect();
    let before = enabled();
    LOCAL.with(|l| l.set(Some(false)));
    format!(
        "{before} {} {} {} {} {} {} {} {} {} {}",
        enabled(),
        a.is_subset(&b), b.is_subset(&a), a.is_superset(&a), a.is_disjoint(&b),
        d.is_subset(&c), c.is_subset(&d), c.is_superset(&d), c.is_disjoint(&e), c.is_disjoint(&d)
    )
}
