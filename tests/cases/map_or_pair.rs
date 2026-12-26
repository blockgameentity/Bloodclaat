//! `map_or` that makes a pair of options out of one of a pair, taken apart as it is made.
fn after(after: Option<(String, u32)>) -> String {
    let (at, id) = after.map_or((None, None), |(at, id)| (Some(at), Some(id)));
    format!("{at:?} {id:?}")
}

fn either(n: Option<u32>) -> String {
    let (even, odd): (Option<u32>, Result<u32, String>) =
        n.map_or_else(|| (None, Err("none".to_string())), |n| if n % 2 == 0 { (Some(n), Err("even".to_string())) } else { (None, Ok(n)) });
    format!("{even:?} {odd:?}")
}

fn main() {
    println!("{} | {}", after(None), after(Some(("x".into(), 4))));
    println!("{} | {} | {}", either(None), either(Some(2)), either(Some(3)));
}
