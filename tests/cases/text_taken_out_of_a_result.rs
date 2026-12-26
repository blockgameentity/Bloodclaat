// A text that an arm takes out of what `?` answered, given on at once, beside arms that make one.
#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

pub struct Row {
    values: Vec<Value>,
}

pub trait FromValue: Sized {
    fn from_value(v: &Value) -> Result<Self, String>;
}

impl FromValue for Value {
    fn from_value(v: &Value) -> Result<Self, String> {
        if let Value::Blob(b) = v { Err(format!("a blob of {}", b.len())) } else { Ok(v.clone()) }
    }
}

impl Row {
    pub fn get<T: FromValue>(&self, i: usize) -> Result<T, String> {
        T::from_value(self.values.get(i).ok_or("no such column")?)
    }
}

pub struct Rows {
    left: Vec<Row>,
}

impl Drop for Rows {
    fn drop(&mut self) {
        println!("rows ended with {} left", self.left.len());
    }
}

impl Rows {
    fn next(&mut self) -> Result<Option<Row>, String> {
        Ok(self.left.pop())
    }
}

fn table(mut rows: Rows, count: usize) -> Result<String, Box<dyn std::error::Error>> {
    let mut out = vec![];
    while let Some(row) = rows.next()? {
        let mut vals = vec![];
        for i in 0..count {
            use Value::*;
            vals.push(match row.get(i)? {
                Integer(n) => n.to_string(),
                Text(t) => t,
                Real(n) => n.to_string(),
                _ => "-".into(),
            });
        }
        out.push(vals.join("\t"));
    }
    Ok(out.join("\n"))
}

fn main() {
    let row = |v: Vec<Value>| Row { values: v };
    let good = vec![row(vec![Value::Real(1.5), Value::Null]), row(vec![Value::Integer(-3), Value::Text("né".into())])];
    println!("{:?}", table(Rows { left: good }, 2).map_err(|e| e.to_string()));
    let bad = vec![row(vec![]), row(vec![Value::Text("x".into()), Value::Blob(vec![1, 2])])];
    println!("{:?}", table(Rows { left: bad }, 2).map_err(|e| e.to_string()));
    println!("{:?}", table(Rows { left: vec![row(vec![Value::Null])] }, 2).map_err(|e| e.to_string()));
}
