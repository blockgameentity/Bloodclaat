// An `Err` in one arm of a `match` whose `Ok` type only the other arms say, as serde_json's
// `parse_any_signed_number`.
fn parse(n: u64) -> Result<u64, String> {
    Ok(n)
}

fn check(n: u64) -> Result<u64, String> {
    let value = match n {
        0 => Err("zero".to_string()),
        1 => parse(n),
        _ => Err("large".to_string()),
    };
    let value = match value {
        Ok(v) => Ok(v + 1),
        other => other,
    };
    value
}

fn main() {
    for n in 0..3 {
        println!("{:?}", check(n));
    }
}
