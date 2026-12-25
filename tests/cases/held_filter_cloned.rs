fn steady(stamped: &[(f64, f64)], end: f64, secs: Option<f64>) -> Option<(u64, f64)> {
    let mut found = None;
    if let Some(secs) = secs {
        let from = end - secs;
        let inside = stamped.iter().filter(|(t, _)| *t >= from);
        found = Some((inside.clone().count() as u64, inside.map(|(_, ms)| ms).sum()));
    }
    found
}

fn main() {
    let mut list = Vec::new();
    for k in 0..3 {
        list.push((1.0 + 4.0 * k as f64, 2.0 + k as f64));
    }
    println!("{:?} {:?}", steady(&list, 10.0, Some(6.0)), steady(&list, 10.0, None));
}
