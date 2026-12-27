//@ gap: a function that makes a struct holding a `&mut`, used as a value
// Nobody would put back what the struct took from its owner.
pub struct List<'a> {
    json: &'a mut String,
}

impl<'a> List<'a> {
    pub fn new(json: &'a mut String) -> Self {
        json.push('[');
        List { json }
    }
    pub fn end(self) {
        self.json.push(']');
    }
}

fn with<'a>(out: &'a mut String, make: fn(&'a mut String) -> List<'a>) {
    let list = make(out);
    list.end();
}

pub fn run() -> String {
    let mut out = String::from("s");
    with(&mut out, List::new);
    out
}
