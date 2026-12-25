// A text local that is only narrowed, as a markup reader's `rest`.
fn field_text(rest: &str) -> String {
    let mut out = String::new();
    let mut rest = rest;
    loop {
        let Some(open) = rest.find('<') else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..open]);
        if rest[open..].starts_with("<!--") {
            let Some(end) = rest[open..].find("-->") else {
                break;
            };
            rest = &rest[open + end + 3..];
        } else {
            break;
        }
    }
    out.trim().to_owned()
}

fn walk(text: &str) -> usize {
    let mut rest = text;
    let mut seen = 0;
    while !rest.is_empty() {
        let head = &rest[..1];
        if head == "x" || rest.starts_with('y') {
            seen += 1;
        }
        rest = &rest[1..];
    }
    seen
}

fn name_end(tag: &str) -> usize {
    tag.find('>').unwrap_or(tag.len())
}

fn tags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        rest = &rest[open..];
        let end = name_end(rest);
        out.push(rest[1..end].to_string());
        rest = &rest[end..];
    }
    out
}

// What is answered is kept, so this one stays a copy.
fn last_word(text: &str) -> &str {
    let mut rest = text;
    while let Some(at) = rest.find(' ') {
        rest = &rest[at + 1..];
    }
    rest
}

// The writer of a long string: each turn looks at the bytes of what is left, then narrows it.
fn quotes(text: &str) -> usize {
    let mut rest = text;
    let mut seen = 0;
    while !rest.is_empty() {
        let mut end = 0;
        for (i, b) in rest.as_bytes().iter().enumerate() {
            if *b == b'"' {
                break;
            }
            end = i + 1;
        }
        rest = &rest[end..];
        if !rest.is_empty() {
            if rest.as_bytes()[0] == b'"' {
                seen += 1;
            }
            rest = &rest[1..];
        }
    }
    seen
}

fn main() {
    println!("{}", field_text("639A<!-- generated -->A8DD<x>"));
    let long = "x".repeat(4 * 1024 * 1024);
    println!("{}", walk(&long));
    println!("{}", quotes(&"ab\"".repeat(400_000)));
    println!("{:?}", tags("a<b>c<de>f"));
    println!("{}", last_word("one two three"));
}
