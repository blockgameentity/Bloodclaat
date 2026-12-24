use std::io;

mod short {
    pub use std::io::Result;
}

struct Loud<'a>(&'a std::cell::Cell<u32>);

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

fn direct(fine: bool) -> io::Result<u32> {
    if fine { Ok(1) } else { Err(io::Error::new(io::ErrorKind::Other, "no")) }
}

fn renamed(fine: bool) -> short::Result<Vec<u32>> {
    if fine { Ok(vec![2]) } else { Err(io::Error::new(io::ErrorKind::Other, "no")) }
}

fn held<'a>(log: &'a std::cell::Cell<u32>) -> io::Result<Loud<'a>> {
    Ok(Loud(log))
}

fn text(out: &mut String) -> std::fmt::Result {
    use std::fmt::Write;
    write!(out, "t")
}

pub fn run() -> String {
    let log = std::cell::Cell::new(0);
    let mut out = String::new();
    let a = direct(true).ok();
    let b = renamed(true).ok().map(|v| v.len());
    let c = renamed(false).err().map(|e| e.to_string());
    let d = text(&mut out).ok();
    held(&log).err();
    out.push_str(&format!("{a:?} {b:?} {c:?} {d:?} "));
    out.push_str(&log.get().to_string());
    out
}
