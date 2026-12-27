//! An array of borrowed lists that a method puts one into, held by a struct that a second one keeps a `&mut` of.
use std::io::{self, Write};

trait Names<'n> {
    fn last(&self, at: usize) -> Option<&[u8]>;
    fn keep(&mut self, at: usize, name: &'n [u8]);
    fn forget(&mut self, at: usize);
}

struct Lent<'t> {
    last: [Option<&'t [u8]>; 4],
}

impl Lent<'_> {
    fn new() -> Self {
        Self { last: [None; 4] }
    }
}

impl<'t> Names<'t> for Lent<'t> {
    fn last(&self, at: usize) -> Option<&[u8]> {
        self.last[at]
    }

    fn keep(&mut self, at: usize, name: &'t [u8]) {
        self.last[at] = Some(name);
    }

    fn forget(&mut self, at: usize) {
        self.last[at] = None;
    }
}

struct Owned {
    last: [Vec<u8>; 4],
}

impl<'n> Names<'n> for Owned {
    fn last(&self, at: usize) -> Option<&[u8]> {
        let last = &self.last[at];
        (!last.is_empty()).then_some(last)
    }

    fn keep(&mut self, at: usize, name: &'n [u8]) {
        self.last[at].clear();
        self.last[at].extend_from_slice(name);
    }

    fn forget(&mut self, at: usize) {
        self.last[at].clear();
    }
}

struct Core<W, N> {
    out: W,
    names: N,
    depth: usize,
    poisoned: bool,
}

struct Payload<'a, W, N> {
    core: &'a mut Core<W, N>,
    left: usize,
    done: bool,
}

impl<W: Write, N> Core<W, N> {
    fn start<'n>(&mut self, name: &'n [u8]) -> Result<(), String>
    where
        N: Names<'n>,
    {
        if let Some(last) = self.names.last(self.depth) {
            if last >= name {
                return Err(format!("{:?} after {:?}", String::from_utf8_lossy(name), String::from_utf8_lossy(last)));
            }
        }
        self.names.keep(self.depth, name);
        self.out.write_all(name).map_err(|e| e.to_string())
    }

    fn leave<'n>(&mut self)
    where
        N: Names<'n>,
    {
        self.names.forget(self.depth);
        self.depth -= 1;
    }
}

impl<'a, W: Write, N> Payload<'a, W, N> {
    fn start<'n>(core: &'a mut Core<W, N>, name: &'n [u8], left: usize) -> Result<Self, String>
    where
        N: Names<'n>,
    {
        core.start(name)?;
        Ok(Payload { core, left, done: false })
    }

    fn finish(mut self) -> Result<(), String> {
        if self.left != 0 {
            return Err(format!("{} bytes are missing", self.left));
        }
        self.done = true;
        Ok(())
    }
}

impl<W: Write, N> Write for Payload<'_, W, N> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.core.poisoned || bytes.len() > self.left {
            self.core.poisoned = true;
            return Err(io::Error::other("too much"));
        }
        let n = self.core.out.write(bytes)?;
        self.left -= n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.core.out.flush()
    }
}

impl<W, N> Drop for Payload<'_, W, N> {
    fn drop(&mut self) {
        if !self.done {
            self.core.poisoned = true;
        }
    }
}

fn file<'n, W: Write, N: Names<'n>>(core: &mut Core<W, N>, name: &'n [u8], bytes: &[u8], size: usize) -> Result<(), String> {
    let mut payload = Payload::start(core, name, size)?;
    payload.write_all(bytes).map_err(|e| e.to_string())?;
    payload.flush().map_err(|e| e.to_string())?;
    payload.finish()
}

fn walk<'n, N: Names<'n>>(names: N, tree: &'n [(Vec<u8>, usize)]) -> (Vec<Result<(), String>>, Vec<u8>, bool) {
    let mut core = Core { out: Vec::new(), names, depth: 1, poisoned: false };
    let mut each = Vec::new();
    for (name, size) in tree {
        each.push(file(&mut core, name, b"12", *size));
    }
    core.leave();
    core.depth += 1;
    each.push(file(&mut core, &tree[0].0, b"", 0));
    (each, core.out, core.poisoned)
}

fn main() {
    let tree: Vec<(Vec<u8>, usize)> = [("a", 2), ("c", 2), ("b", 2), ("d", 3), ("e", 1)].iter().map(|(n, s)| (n.as_bytes().to_vec(), *s)).collect();
    let (each, out, poisoned) = walk(Lent::new(), &tree);
    println!("{each:?} {:?} {poisoned}", String::from_utf8_lossy(&out));
    let (each, out, poisoned) = walk(Owned { last: [vec![], vec![], vec![], vec![]] }, &tree[..2]);
    println!("{each:?} {:?} {poisoned}", String::from_utf8_lossy(&out));
}
