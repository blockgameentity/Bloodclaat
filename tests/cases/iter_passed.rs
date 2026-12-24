// Iterators whose closures only read, passed to a function and joined with `chain`: listing their
// items early is not to be told from making them as they are asked for.
fn joined<'a>(lines: impl Iterator<Item = &'a str>) -> String {
    lines.collect::<Vec<_>>().join(",")
}
fn total(n: impl Iterator<Item = usize>) -> usize {
    n.sum()
}
pub fn run() -> String {
    let words: Vec<String> = ["a", "bb", "ccc"].iter().map(|s| s.to_string()).collect();
    let pairs: Vec<(usize, usize)> = vec![(1, 2), (3, 4)];
    let one = joined(words.iter().map(String::as_str));
    let two = total(words.iter().map(|w| w.len()));
    let three = total(pairs.iter().map(|&(a, _)| a));
    let four: Vec<u32> = [1u32, 2].into_iter().chain([0]).collect();
    let five: Vec<usize> = words.iter().filter(|w| !w.is_empty()).map(|w| w.len()).chain(pairs.iter().map(|p| p.1)).collect();
    let six: Vec<usize> = words.iter().map(|w| w.len()).filter(|l| *l > 1).take(1).chain(std::iter::once(9)).collect();
    let eight: Vec<Option<u32>> = [5u32].iter().copied().map(Some).chain(std::iter::once(None)).collect();
    let mut nine = Vec::new();
    for x in words.iter().map(String::as_str).chain(words.iter().take_while(|w| w.len() < 3).map(String::as_str)) {
        nine.push(x.to_string());
    }
    format!("{one} {two} {three} {four:?} {five:?} {six:?} {eight:?} {nine:?}")
}
