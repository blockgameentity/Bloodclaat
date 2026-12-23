use base::*;

struct Seven;

impl Visit for Seven {
    fn visit<V: Visitor>(&self, v: &mut V) {
        v.see(7);
    }
}

pub fn run() -> String {
    let a = Root(1).push(&Seven).push(&Seven);
    format!("{}", a.0)
}
