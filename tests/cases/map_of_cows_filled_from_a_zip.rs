// A map in a `LazyLock` that is filled from two iterators side by side, its values `Cow::Owned`, as aws-runtime's
// `FEATURE_ID_TO_METRIC_VALUE`.
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Metric {
    Waiter,
    Paginator,
    Retry,
}

impl Metric {
    fn iter() -> impl Iterator<Item = &'static Metric> {
        const VARIANTS: &[Metric] = &[Metric::Waiter, Metric::Paginator, Metric::Retry];
        VARIANTS.iter()
    }
}

struct Names {
    at: usize,
}

impl Iterator for Names {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        self.at += 1;
        Some(format!("m{}", self.at))
    }
}

static VALUES: LazyLock<HashMap<Metric, Cow<'static, str>>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (metric, value) in Metric::iter().cloned().zip(Names { at: 0 }).take(350) {
        m.insert(metric, Cow::Owned(value));
    }
    m
});

// Without the zip, and into a set.
fn plain() -> usize {
    let mut m = HashMap::new();
    let mut s = std::collections::HashSet::new();
    for metric in Metric::iter().cloned() {
        m.insert(metric, 1);
    }
    for metric in Metric::iter().cloned() {
        s.insert(metric);
    }
    m.len() * 10 + s.len()
}

fn main() {
    println!("{}", plain());
    for m in Metric::iter() {
        println!("{:?} {}", m, VALUES.get(m).expect("known"));
    }
    println!("{}", VALUES.len());
}
