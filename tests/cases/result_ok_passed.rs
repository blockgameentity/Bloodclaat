// `Result::ok` handed to an adapter as a function.
use std::str::FromStr;

fn numbers(text: &str) -> Vec<u32> {
    text.split(' ').map(|w| u32::from_str(w)).filter_map(Result::ok).collect()
}

pub fn run() -> String {
    let flat: Vec<u32> = [1u32, 2, 3].iter().map(|n| if *n == 2 { Err("no".to_string()) } else { Ok(*n) }).filter_map(Result::ok).collect();
    let words: Vec<String> = ["a", "", "b"].iter().map(|w| if w.is_empty() { Err(()) } else { Ok(w.to_string()) }).filter_map(Result::ok).collect();
    let first: Vec<u32> = "7 8 x 9".split(' ').map(|w| w.parse::<u32>()).map_while(Result::ok).collect();
    format!("{:?} {flat:?} {words:?} {first:?}", numbers("4 x 5"))
}
