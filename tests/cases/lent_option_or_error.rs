// `let x = o.ok_or(e)?` of an `Option<&T>`, where `?` converts the error, as the interceptors of the AWS SDK do.
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Input {
    bucket: String,
    size: u32,
}

struct Context {
    input: Option<Input>,
    name: Option<String>,
}

#[derive(Debug)]
enum Missing {
    Input,
    Name,
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing {:?}", self)
    }
}

impl Error for Missing {}

impl Context {
    fn input(&self) -> Option<&Input> {
        self.input.as_ref()
    }
    fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

fn told(c: &Context, sizes: &mut Vec<u32>) -> Result<usize, Box<dyn Error + Send + Sync>> {
    let input = c.input().ok_or("failed to downcast to Input")?;
    sizes.push(input.size);
    let name = c.name().ok_or(Missing::Name)?;
    Ok(input.bucket.len() + name.len())
}

fn same(c: &Context) -> Result<&Input, Missing> {
    let input = c.input().ok_or(Missing::Input)?;
    if input.size > 100 {
        return Err(Missing::Name);
    }
    Ok(input)
}

fn main() {
    let mut sizes = Vec::new();
    let full = Context {
        input: Some(Input { bucket: "photos".to_string(), size: 3 }),
        name: Some("ab".to_string()),
    };
    let nameless = Context {
        input: Some(Input { bucket: "b".to_string(), size: 300 }),
        name: None,
    };
    let empty = Context { input: None, name: None };
    for c in [&full, &nameless, &empty] {
        match told(c, &mut sizes) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("{e}"),
        }
        println!("{:?}", same(c).map(|i| i.size));
    }
    println!("{sizes:?}");
}
