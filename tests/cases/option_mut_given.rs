// An Option of `&mut` that is not written through is taken apart as any other.
fn read(t: Option<&mut u64>) -> u64 {
    match t {
        Some(n) => *n,
        None => 0,
    }
}

fn main() {
    let mut a = 5;
    println!("{} {}", read(Some(&mut a)), read(None));
}
