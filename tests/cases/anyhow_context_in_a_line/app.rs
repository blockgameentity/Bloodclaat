// `context` and `with_context` as one call: a constant message, one put together of what is in reach, and those that must stay
// a `match`: a message that is made before the value is known, one that counts, one that gives a value away, one of several steps.
use anyhow::{Context, Result};
use std::cell::Cell;
use std::path::Path;

fn number(text: &str) -> Result<i64> {
    text.parse::<i64>().context("is that a number? (${text} is \"not\")")
}

fn from_path(path: &Path, text: &str) -> Result<i64> {
    let n: i64 = text.parse().with_context(|| format!("parsing {} of {text:?}", path.display()))?;
    Ok(n + 1)
}

fn twice(path: &Path, text: &str) -> Result<i64> {
    let n = from_path(path, text).context("once")?;
    from_path(path, &format!("{n}x")).with_context(|| format!("twice, {n}")).context("over all")
}

fn first(list: &[i64]) -> Result<i64> {
    let kept = list.iter().copied().find(|n| *n > 2);
    let n = kept.context("none over two")?;
    Ok(n)
}

fn either(list: &[i64], other: Option<i64>) -> Result<i64> {
    let n = list.first().copied().or_else(|| other.filter(|n| *n != 4)).context("neither")?;
    Ok(n)
}

fn named(list: &[i64], what: &str) -> Result<i64> {
    list.first().copied().with_context(|| format!("no {what} among {}", list.len()))
}

fn said(count: &Cell<u32>, text: &str) -> String {
    count.set(count.get() + 1);
    format!("{text} #{}", count.get())
}

fn counted(count: &Cell<u32>, text: &str) -> Result<i64> {
    let n: i64 = text.parse().context(said(count, "made at once"))?;
    let m: i64 = text[1..].parse().with_context(|| said(count, "made late"))?;
    Ok(n + m)
}

fn given(text: &str, message: String) -> Result<i64> {
    let n: i64 = text.parse().with_context(|| message)?;
    Ok(n)
}

fn stepped(text: &str) -> Result<i64> {
    text.parse::<i64>().with_context(|| {
        let mut s = String::from("steps:");
        for c in text.chars() {
            s.push(' ');
            s.push(c);
        }
        s
    })
}

fn both(a: &str, b: &str) -> Result<(i64, i64)> {
    Ok((number(a).context("left")?, number(b).context("right")?))
}

// The error leaves in the arm, with no `Result` made first.
fn second(line: &str) -> Result<(u16, usize)> {
    Ok((line.split_whitespace().nth(1).and_then(|c| c.parse().ok()).with_context(|| format!("bad line {line:?}"))?, line.len()))
}

fn main() {
    for line in ["a 200 ok", "a", "a b"] {
        println!("{:?}", second(line).map_err(|e| e.to_string()));
    }
    let count = Cell::new(0);
    let path = Path::new("/a/b");
    for text in ["12", "7", "x", ""] {
        println!("{:#}", number(text).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", from_path(path, text).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", twice(path, text).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", given(text, format!("given {text}")).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", stepped(text).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", both("1", text).map_or_else(|e| format!("{e:#}"), |n| format!("{n:?}")));
        println!("{}", counted(&count, text).map_or_else(|e| format!("{e:#}"), |n| n.to_string()));
        println!("{}", count.get());
    }
    for list in [&[1, 5][..], &[1], &[]] {
        println!("{:?}", first(list).map_err(|e| e.to_string()));
        println!("{:?} {:?}", either(list, Some(3)).map_err(|e| e.to_string()), either(list, Some(4)).map_err(|e| e.to_string()));
        println!("{:?}", named(list, "number").map_err(|e| e.to_string()));
    }
}
