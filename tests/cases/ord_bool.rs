// `Ord` on `bool`: false before true.
fn main() {
    for a in [false, true] {
        for b in [false, true] {
            let c = match a.cmp(&b) { std::cmp::Ordering::Less => "<", std::cmp::Ordering::Equal => "=", std::cmp::Ordering::Greater => ">" };
            let p = match a.partial_cmp(&b) { Some(std::cmp::Ordering::Less) => true, _ => false };
            println!("{c} {p} {} {}", a.max(b), a.min(b));
        }
    }
}
