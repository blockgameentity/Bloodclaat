// A `RefCell` that a local holds and closures write to, read by the function after.
use std::cell::RefCell;

fn expand_env(text: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match lookup(name) {
                    Some(v) => out.push_str(&v),
                    None => out.push('?'),
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn expand(template: &str, lookup: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let missing = RefCell::new(None);
    let expanded = expand_env(template, &|name| {
        let v = lookup(name);
        if v.is_none() {
            missing.borrow_mut().get_or_insert_with(|| name.to_string());
        }
        v
    });
    if let Some(name) = missing.into_inner() {
        return Err(format!("%{name}% is not set"));
    }
    Ok(expanded)
}

fn home(name: &str) -> Option<String> {
    if name == "HOME" { Some("/home/x".to_string()) } else { None }
}

fn counted(words: &[&str]) -> (usize, Vec<String>) {
    let seen = RefCell::new(Vec::new());
    let longest = RefCell::new(0usize);
    let note = |w: &str| {
        seen.borrow_mut().push(w.to_uppercase());
        if w.len() > *longest.borrow() {
            *longest.borrow_mut() = w.len();
        }
    };
    for w in words {
        note(w);
    }
    if words.len() > 3 {
        return (seen.borrow().len(), Vec::new());
    }
    let n = *longest.borrow();
    (n, seen.into_inner())
}

fn swapped() -> (i32, i32, bool, String) {
    let n = RefCell::new(4);
    let old = n.replace(7);
    let held = n.borrow_mut();
    let busy = n.try_borrow_mut().is_err();
    drop(held);
    let shown = format!("{:?}", n.borrow());
    (old, n.into_inner(), busy, shown)
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn dropped() {
    let slot = RefCell::new(Vec::new());
    let put = |name| slot.borrow_mut().push(Loud(name));
    put("a");
    put("b");
    println!("held {}", slot.borrow().len());
}

fn main() {
    println!("{:?}", expand("%HOME%/x", &home));
    println!("{:?}", expand("%NONE%/x/%OTHER%", &home));
    println!("{:?}", counted(&["ab", "abcd", "a"]));
    println!("{:?}", counted(&["ab", "abcd", "a", "x"]));
    println!("{:?}", swapped());
    dropped();
}
