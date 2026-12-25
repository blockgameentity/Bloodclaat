// `and_then` into a method that answers by copy what Rust lends.
#[derive(Clone)]
pub struct AnyValue(std::sync::Arc<u32>);

#[derive(Clone)]
pub struct Arg {
    vals: Vec<Vec<AnyValue>>,
}

impl Arg {
    fn first(&self) -> Option<&AnyValue> {
        self.vals.iter().flatten().next()
    }
}

pub struct Matches {
    args: Vec<(String, Arg)>,
}

impl Matches {
    fn arg(&self, id: &str) -> Result<Option<&Arg>, String> {
        if id.is_empty() {
            return Err("empty".to_string());
        }
        Ok(self.args.iter().find(|(k, _)| k == id).map(|(_, a)| a))
    }

    fn try_get_one(&self, id: &str) -> Result<Option<&u32>, String> {
        let arg = self.arg(id)?;
        let value = match arg.and_then(|a| a.first()) {
            Some(value) => value,
            None => {
                return Ok(None);
            }
        };
        Ok(Some(&*value.0))
    }
}

pub fn run() -> String {
    let m = Matches { args: vec![("a".to_string(), Arg { vals: vec![vec![AnyValue(std::sync::Arc::new(7))]] }), ("b".to_string(), Arg { vals: Vec::new() })] };
    format!("{:?} {:?} {:?} {:?}\n", m.try_get_one("a"), m.try_get_one("b"), m.try_get_one("c"), m.try_get_one(""))
}
