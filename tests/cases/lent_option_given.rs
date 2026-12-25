//! An `Option` of a value lent to a function that takes `Option<&T>`, and one built to be compared
//! with an `Option<&T>`, as in clap's error messages.

#[derive(PartialEq, Clone)]
enum Value {
    Text(String),
    Number(u32),
}

struct Error {
    kept: Vec<(u32, Value)>,
}

impl Error {
    fn get(&self, key: u32) -> Option<&Value> {
        for (k, v) in &self.kept {
            if *k == key {
                return Some(v);
            }
        }
        None
    }
}

#[derive(Clone)]
struct Styled(String);

fn formatted(message: &str, usage: Option<&Styled>) -> Styled {
    let mut out = Styled(message.to_string());
    if let Some(u) = usage {
        out.0.push_str(&u.0);
    }
    out
}

fn format(message: String, usage: Option<Styled>) -> Styled {
    formatted(&message, usage.as_ref())
}

fn twice(error: &Error) -> u32 {
    let mut prior = error.get(1);
    let mut said = 0;
    if let Some(Value::Text(invalid)) = error.get(0) {
        if Some(&Value::Text(invalid.clone())) == prior {
            prior = None;
            said = 1;
        } else {
            said = 2;
        }
    }
    if let Some(p) = prior {
        said += match p {
            Value::Text(_) => 10,
            Value::Number(n) => *n,
        };
    }
    said
}

pub fn run() -> String {
    let same = Error { kept: vec![(0, Value::Text("a".to_string())), (1, Value::Text("a".to_string()))] };
    let other = Error { kept: vec![(0, Value::Text("a".to_string())), (1, Value::Number(5))] };
    format!(
        "{} {} {} {}",
        format("m".to_string(), Some(Styled("u".to_string()))).0,
        format("n".to_string(), None).0,
        twice(&same),
        twice(&other),
    )
}
