fn pick(a: Option<u32>, b: Option<u32>) -> u32 {
    if a.is_none() && b.is_none() {
        0
    } else if let (Some(x), None) = (a, b) {
        x
    } else if let (None, Some(y)) = (a, b) {
        y * 10
    } else {
        100
    }
}

fn main() {
    let mut seen = 0;
    if seen > 0 {
        seen += 1;
    } else if let (Some(x), Some(y)) = (Some(2), Some(3)) {
        seen += x * y;
    }
    println!(
        "{} {} {} {} {seen}",
        pick(None, None),
        pick(Some(1), None),
        pick(None, Some(2)),
        pick(Some(1), Some(2))
    );
}
