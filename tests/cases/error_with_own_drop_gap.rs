//@ gap: Failed as dyn Error: it has drop work, the `Drop` of Failed
// An error whose `Drop` can be seen to run: a `dyn Error` is never ended here, and this one cannot be told early.
use std::cell::Cell;
use std::error::Error;
use std::fmt;

thread_local! {
    static ENDED: Cell<u32> = const { Cell::new(0) };
}

#[derive(Debug)]
struct Failed {
    code: u32,
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed with {}", self.code)
    }
}

impl Error for Failed {}

impl Drop for Failed {
    fn drop(&mut self) {
        ENDED.with(|n| n.set(n.get() + self.code));
    }
}

fn go(code: u32) -> Result<u32, Box<dyn Error>> {
    if code > 1 { Err(Box::new(Failed { code })) } else { Ok(code) }
}

pub fn run() -> String {
    let shown = match go(3) {
        Ok(n) => n.to_string(),
        Err(e) => e.to_string(),
    };
    format!("{shown} {}", ENDED.with(|n| n.get()))
}
