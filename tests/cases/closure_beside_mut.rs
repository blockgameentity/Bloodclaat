//! A closure that reads one field while the method it is passed to changes another.
struct Cursor {
    at: u32,
}

impl Cursor {
    fn step<F: FnMut(u32) -> u32>(&mut self, mut f: F) -> u32 {
        self.at = f(self.at);
        self.at
    }
}

struct Finder {
    by: u32,
    cursor: Cursor,
}

impl Finder {
    fn add(&self, x: u32) -> u32 {
        x + self.by
    }
}

impl Finder {
    fn next(&mut self) -> u32 {
        self.cursor.step(|x| self.by * 10 + x)
    }
    fn prev(&mut self) -> u32 {
        self.cursor.step(|x| x + self.by)
    }
}

pub fn run() -> String {
    let mut f = Finder { by: 3, cursor: Cursor { at: 1 } };
    let a = f.next();
    let b = f.prev();
    format!("{a} {b} {}\n", f.add(0))
}
