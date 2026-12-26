enum Value {
    Null,
    Text(String),
    List(Vec<Value>),
}

trait Visit {
    type Out;
    fn text(self, s: String) -> Self::Out;
    fn list(self, n: Vec<Value>) -> Self::Out;
}

trait Made {
    fn made(s: String) -> Self;
}

impl Made for String {
    fn made(s: String) -> String {
        s
    }
}

struct Count;

impl Visit for Count {
    type Out = usize;
    fn text(self, s: String) -> usize {
        s.len()
    }
    fn list(self, n: Vec<Value>) -> usize {
        n.len()
    }
}

impl Value {
    #[cold]
    fn invalid<E: Made>(&self, what: &dyn std::fmt::Display) -> E {
        let name = match self {
            Value::Null => "null",
            Value::Text(_) => "text",
            Value::List(_) => "list",
        };
        E::made(format!("{name}, not {what}"))
    }

    fn visit<V: Visit>(self, visitor: V) -> Result<V::Out, String> {
        match self {
            Value::Text(s) => Ok(visitor.text(s)),
            Value::List(l) => Ok(visitor.list(l)),
            _ => Err(self.invalid(&"a list")),
        }
    }
}

fn main() {
    for v in [Value::Null, Value::Text("abc".into()), Value::List(vec![Value::Null])] {
        println!("{:?}", v.visit(Count));
    }
}
