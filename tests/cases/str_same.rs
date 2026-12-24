//! `ptr::eq` of two texts before `==` of the same two, as a shortcut: it changes no answer.
fn count(names: &[&str], wanted: &str) -> usize {
    let mut found = 0;
    for name in names {
        if std::ptr::eq(*name, wanted) || *name == wanted {
            found += 1;
        }
    }
    found
}

pub fn run() -> String {
    let made = String::from("draw");
    let names = ["draw", "copy", &made];
    format!("{} {} {}", count(&names, "draw"), count(&names, "copy"), count(&names, "none"))
}
