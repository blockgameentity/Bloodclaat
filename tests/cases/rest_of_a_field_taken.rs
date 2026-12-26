// A match that takes a field of `self` apart, whose last arm uses all of `self`: serde's ContentDeserializer.
#[derive(Debug, Clone)]
enum Content {
    Text(String),
    Bytes(Vec<u8>),
    Small(u8),
    List(Vec<Content>),
    Unit,
}

struct Reader {
    content: Content,
    place: u32,
}

struct Outer {
    reader: Reader,
    name: String,
}

impl Reader {
    fn invalid(self, wanted: &str) -> String {
        let what = match &self.content {
            Content::List(v) => format!("a list of {}", v.len()),
            other => format!("{other:?}"),
        };
        format!("{what} at {}, wanted {wanted}", self.place)
    }

    fn identifier(self) -> Result<String, String> {
        match self.content {
            Content::Text(v) => Ok(v),
            Content::Bytes(v) => Ok(format!("{v:?}")),
            Content::Small(v) => Ok(v.to_string()),
            _ => Err(self.invalid("a name")),
        }
    }

    fn place_or(self) -> (String, u32) {
        match self.content {
            Content::Text(v) => (v, 0),
            _ => (String::new(), self.place),
        }
    }
}

impl Outer {
    fn list(self) -> Result<Vec<Content>, String> {
        match self.reader.content {
            Content::List(v) => Ok(v),
            _ => {
                let name = self.name;
                Err(name + ": " + &self.reader.invalid("a list"))
            }
        }
    }
}

fn all() -> Vec<Content> {
    vec![Content::Text("id".into()), Content::Bytes(vec![1, 2]), Content::Small(7), Content::List(vec![Content::Unit, Content::Small(1)]), Content::Unit]
}

pub fn run() -> String {
    let mut out = String::new();
    for (n, content) in all().into_iter().enumerate() {
        let place = n as u32;
        let reader = || Reader { content: content.clone(), place };
        out += &format!("{:?} {:?} {:?}\n", reader().identifier(), reader().place_or(), Outer { reader: reader(), name: format!("o{n}") }.list());
    }
    out
}
