//! An `Ok` that answers for an arm over a tuple of two results, where the other arm is the one that
//! names the error.
struct Reader {
    left: u32,
}

impl Reader {
    fn take(&mut self) -> Result<u32, String> {
        if self.left == 0 {
            return Err("empty".to_string());
        }
        self.left -= 1;
        Ok(self.left)
    }

    fn end(&self) -> Result<(), String> {
        if self.left > 1 {
            return Err(format!("{} left", self.left));
        }
        Ok(())
    }

    fn one(&mut self) -> Result<u32, String> {
        let ret = self.take();
        match (ret, self.end()) {
            (Ok(ret), Ok(())) => Ok(ret),
            (Err(err), _) | (_, Err(err)) => Err(err),
        }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for left in [0, 2, 5] {
        let mut reader = Reader { left };
        out.push_str(&format!("{:?}\n", reader.one()));
    }
    out
}
