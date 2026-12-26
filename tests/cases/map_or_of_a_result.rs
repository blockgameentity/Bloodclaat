//! `map_or` with `Ok(None)` for nothing: the two types of the answer stand in no part of it, as in
//! amq_protocol_uri's `int_queryparam`.
use std::num::ParseIntError;
use std::str::FromStr;

fn param<T: FromStr<Err = ParseIntError>>(pairs: &[(String, String)], name: &str) -> Result<Option<T>, String> {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map_or(Ok(None), |(_, value)| value.parse::<T>().map(Some))
        .map_err(|e: ParseIntError| e.to_string())
}

pub fn run() -> String {
    let pairs = vec![("size".to_string(), "12".to_string()), ("bad".to_string(), "x".to_string())];
    format!("{:?} {:?} {:?}", param::<u16>(&pairs, "size"), param::<u32>(&pairs, "none"), param::<u64>(&pairs, "bad"))
}
