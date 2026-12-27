//! A writer that a call makes over a `&mut String`, used up by the method called on it.
pub enum Doc {
    Num(u32),
    List(Vec<Doc>),
}

pub struct ValueWriter<'a> {
    output: &'a mut String,
}

pub struct ListWriter<'a> {
    json: &'a mut String,
    started: bool,
}

impl<'a> ValueWriter<'a> {
    pub fn new(output: &'a mut String) -> Self {
        ValueWriter { output }
    }
    pub fn doc(self, value: &Doc) {
        match value {
            Doc::Num(n) => self.output.push_str(&n.to_string()),
            Doc::List(values) => {
                let mut list = self.start_list();
                for value in values {
                    list.value().doc(value);
                }
                list.finish();
            }
        }
    }
    pub fn start_list(self) -> ListWriter<'a> {
        ListWriter::new(self.output)
    }
}

impl<'a> ListWriter<'a> {
    fn new(output: &'a mut String) -> Self {
        output.push('[');
        Self { json: output, started: false }
    }
    pub fn value(&mut self) -> ValueWriter<'_> {
        if self.started {
            self.json.push(',');
        } else {
            self.started = true;
        }
        ValueWriter::new(self.json)
    }
    pub fn finish(self) {
        self.json.push(']');
    }
}

pub fn run() -> String {
    let mut out = String::new();
    ValueWriter::new(&mut out).doc(&Doc::List(vec![Doc::Num(1), Doc::List(vec![]), Doc::List(vec![Doc::Num(2), Doc::Num(3)])]));
    out
}
