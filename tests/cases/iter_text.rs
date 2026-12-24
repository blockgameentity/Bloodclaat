// The iterators over a string as objects: lent to a function, asked for what they have left.
fn esc<I>(chars: &mut I) -> u32
where
    I: Iterator<Item = (usize, char)>,
{
    match chars.next() {
        Some((i, c)) => i as u32 * 1000 + c as u32,
        None => 0,
    }
}

fn byte(x: &mut impl Iterator<Item = u8>) -> u32 {
    x.next().unwrap_or(0) as u32
}

fn word<'a>(x: &mut impl Iterator<Item = &'a str>) -> &'a str {
    x.next().unwrap_or("-")
}

fn number(x: &mut impl Iterator<Item = u32>) -> u32 {
    x.next().unwrap_or(0)
}

fn first(x: &mut impl Iterator<Item = char>) -> char {
    x.next().unwrap_or('-')
}

pub fn run() -> String {
    let s = String::from("aébcde fg");
    let mut out = String::new();

    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        let e = esc(&mut chars);
        out.push_str(&format!("{i}{c}{e} "));
    }

    let mut bytes = s.bytes();
    let b = byte(&mut bytes);
    out.push_str(&format!("{b} {:?} ", bytes.next()));

    let mut rest = s.chars();
    let a = rest.next();
    let taken = first(&mut rest);
    out.push_str(&format!("{a:?} {taken} [{}] ", rest.as_str()));
    let more: String = rest.collect();
    out.push_str(&format!("{more} "));

    let mut left = s.chars();
    left.next();
    out.push_str(&format!("{} {:?} ", left.as_str(), left.next()));

    let mut at = s.char_indices();
    at.next();
    at.next();
    out.push_str(&format!("{} ", at.as_str()));

    let mut numbered = s.bytes().enumerate();
    let n = numbered.next();
    for (i, x) in numbered {
        if i > 2 {
            break;
        }
        out.push_str(&format!("{i}:{x} "));
    }
    out.push_str(&format!("{n:?} {} ", byte(&mut s.bytes())));
    out.push(first(&mut s.chars()));
    let t = "one two,three\nfour five\nsix";
    let mut words = t.split_whitespace();
    let w1 = word(&mut words);
    let w2 = words.next();
    let w3 = word(&mut words);
    out.push_str(&format!("{w1} {w2:?} {w3} {} ", words.count()));
    let mut lines = t.lines();
    let l1 = word(&mut lines);
    for line in lines {
        out.push_str(line);
    }
    let mut parts = t.splitn(3, ' ');
    let p1 = word(&mut parts);
    out.push_str(&format!(" {l1} {p1} {:?} ", parts.collect::<Vec<_>>()));
    out.push_str(&format!("{} {} ", word(&mut t.split(',')), number(&mut (7..9))));
    let mut range = 3..9u32;
    let r = number(&mut range);
    out.push_str(&format!("{r} {:?} {}", range.next(), range.map(|x| x * 2).sum::<u32>()));
    let mut peeked = s.chars();
    let one = first(&mut peeked);
    let mut ahead = peeked.peekable();
    let next = ahead.peek().copied();
    let got = ahead.next();
    out.push_str(&format!(" {one} {next:?} {got:?} {:?}", ahead.peek()));
    out
}
