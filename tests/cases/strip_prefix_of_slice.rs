//! `strip_prefix` and `strip_suffix` of a part of a borrowed text, by a text and by a test, asked further.
const SEPARATORS: [&str; 3] = [" - ", " — ", " – "];

fn contains_segment(haystack: &str, segment: &str) -> bool {
    haystack.match_indices(" - ").any(|(start, sep)| {
        haystack[start + sep.len()..]
            .strip_prefix(segment)
            .is_some_and(|rest| rest.is_empty() || SEPARATORS.iter().any(|s| rest.starts_with(s)))
    })
}

fn before(text: &str, end: usize) -> usize {
    text[..end].strip_suffix(char::is_numeric).map_or(0, |rest| rest.len()) + text[..end].strip_suffix("ab").map_or(100, str::len)
}

fn main() {
    println!("{} {}", contains_segment("a - bing — x", "bing"), contains_segment("a - bingo", "bing"));
    println!("{} {}", contains_segment("é - bing", "bing"), contains_segment("bing", "bing"));
    println!("{} {} {}", before("xab1", 4), before("xab1", 3), before("", 0));
}
