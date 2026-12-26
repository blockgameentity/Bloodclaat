//! An `Ok` that answers for an arm over a tuple of two results, inside an arm of a `match` that is
//! bound first, as in serde_json's `deserialize_any`.
struct Reader {
    left: u32,
}

impl Reader {
    fn take(&mut self) -> Result<String, String> {
        if self.left == 0 {
            return Err("empty".to_string());
        }
        self.left -= 1;
        Ok(format!("item {}", self.left))
    }

    fn end(&mut self) -> Result<(), String> {
        if self.left > 1 {
            return Err(format!("{} left", self.left));
        }
        Ok(())
    }

    fn null(&self) -> Result<String, String> {
        Ok(format!("null at {}", self.left))
    }

    fn any(&mut self, kind: u8) -> Result<String, String> {
        let value = match kind {
            b'n' => self.null(),
            b'[' => {
                self.left += 1;
                let ret = self.take();
                match (ret, self.end()) {
                    (Ok(ret), Ok(())) => Ok(ret),
                    (Err(err), _) | (_, Err(err)) => Err(err),
                }
            }
            b'{' => {
                let ret = self.take();
                match (ret, self.end()) {
                    (Ok(ret), Ok(())) => Ok(ret),
                    (Err(err), _) | (_, Err(err)) => Err(err),
                }
            }
            _ => Err("kind".to_string()),
        };
        match value {
            Ok(value) => Ok(value),
            Err(err) => Err(format!("{err}, at {}", self.left)),
        }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for left in [0, 1, 5] {
        for kind in [b'n', b'[', b'{', b'x'] {
            let mut reader = Reader { left };
            out.push_str(&format!("{:?}\n", reader.any(kind)));
        }
    }
    out
}
