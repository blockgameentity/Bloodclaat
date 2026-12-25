// What split_first and split_last leave of bytes, answered by the function that cut it.
struct Parsed<'i> {
    value: u8,
    input: &'i [u8],
}

fn first(input: &[u8]) -> Option<Parsed<'_>> {
    let (&value, tail) = input.split_first()?;
    Some(Parsed { value, input: tail })
}

fn last(input: &[u8]) -> Option<(u8, &[u8])> {
    let (&value, head) = input.split_last()?;
    Some((value, head))
}

fn run() -> String {
    let data = b"abcd";
    let mut shown = String::new();
    let mut rest: &[u8] = data;
    while let Some(p) = first(rest) {
        shown.push_str(&format!("{}:{} ", p.value, p.input.len()));
        rest = p.input;
    }
    let mut back: &[u8] = data;
    while let Some((byte, head)) = last(back) {
        shown.push_str(&format!("{byte}/{} ", head.len()));
        back = head;
    }
    shown
}

fn main() {
    println!("{}", run());
}
