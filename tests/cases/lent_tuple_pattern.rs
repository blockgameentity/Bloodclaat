//! A tuple pattern over a tuple that is only lent: nested in a closure's parameter, and in a
//! `let else` of a list's first element.
use std::collections::BTreeMap;

fn slug(env: &[(String, String)]) -> String {
    let Some((k, v)) = env.first() else { return "plain".to_string() };
    format!("{k}-{v}")
}

fn base(samples: &BTreeMap<(String, u64, usize), (f64, u64)>, hash: &str) -> BTreeMap<u64, f64> {
    let of = |a: usize| samples.iter().filter(move |((h, _, x), _)| h == hash && *x == a);
    of(0).filter(|(_, v)| v.1 > 0).map(|((_, c, _), v)| (*c, v.0 / v.1 as f64)).collect()
}

pub fn run() -> String {
    let samples: BTreeMap<(String, u64, usize), (f64, u64)> =
        (0..6).map(|n| (("h".to_string(), n, (n % 2) as usize), (n as f64 * 3.0, n))).collect();
    let base = base(&samples, "h");
    let env = vec![("A".to_string(), "1".to_string())];
    format!("{} {:?} {} {}\n", base.len(), base.get(&3), slug(&env), slug(&[]))
}
