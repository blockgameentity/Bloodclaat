//! A tuple whose second part is what follows a prefix or the whole text, which is used again after.
fn colour(word: &str) -> Result<(bool, u8), String> {
    let word = word.to_ascii_lowercase();
    let (bright, base) = match word.strip_prefix("bright-") {
        Some(b) => (true, b),
        None => (false, word.as_str()),
    };
    let c = match base {
        "black" => 0,
        "red" => 1,
        _ => return Err(format!("unknown colour {word:?}")),
    };
    Ok((bright, c))
}

pub fn run() -> String {
    format!("{:?} {:?} {:?} {:?}", colour("Bright-Red"), colour("black"), colour("Pink"), colour("bright-Pink"))
}
