// `str::get` with a range a local or a field holds, as toml_parser's `Source::get_raw_str`.
struct Span {
    at: std::ops::Range<usize>,
}

fn part(text: &str, start: usize, end: usize) -> Option<&str> {
    let index = start..end;
    text.get(index)
}

fn main() {
    let text = "héllo";
    for (a, b) in [(0, 1), (0, 2), (1, 3), (3, 9), (4, 2), (6, 6)] {
        println!("{:?}", part(text, a, b));
    }
    let held = Span { at: 3..5 };
    println!("{:?}", text.get(held.at));
    let from = 3..;
    let to = ..3;
    println!("{:?} {:?}", text.get(from), text.get(to));
}
