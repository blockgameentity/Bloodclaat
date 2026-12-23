// A `let .. else` whose variant pattern binds nothing.
fn has(o: Option<u32>, r: Result<u32, u32>) -> u32 {
    let Some(..) = o else { return 1 };
    let Err(..) = r else { return 2 };
    3
}

fn main() {
    println!("{} {} {}", has(None, Ok(1)), has(Some(1), Ok(1)), has(Some(1), Err(1)));
}
