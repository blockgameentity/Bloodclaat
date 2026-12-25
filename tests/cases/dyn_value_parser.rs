// A trait only a blanket over a bound implements, behind a `Box`, as clap's `AnyValueParser` over
// `TypedValueParser`: the enum holds the types turned into it, whose impls are written per type.
use std::fmt::Debug;
use std::marker::PhantomData;

trait Typed: Clone {
    type Value: Debug;
    fn parse(&self, text: &str) -> Result<Self::Value, String>;
}

trait AnyParser {
    fn shown(&self, text: &str) -> Result<String, String>;
    fn clone_any(&self) -> Box<dyn AnyParser>;
}

impl<T, P> AnyParser for P
where
    T: Debug + 'static,
    P: Typed<Value = T> + 'static,
{
    fn shown(&self, text: &str) -> Result<String, String> {
        self.parse(text).map(|v| format!("{v:?}"))
    }

    fn clone_any(&self) -> Box<dyn AnyParser> {
        Box::new(self.clone())
    }
}

#[derive(Clone)]
struct Text;

#[derive(Clone)]
struct Ranged<N> {
    most: i64,
    of: PhantomData<N>,
}

impl Typed for Text {
    type Value = String;
    fn parse(&self, text: &str) -> Result<String, String> {
        Ok(text.to_string())
    }
}

impl Typed for Ranged<u8> {
    type Value = u8;
    fn parse(&self, text: &str) -> Result<u8, String> {
        let n: i64 = text.parse().map_err(|_| format!("not a number: {text}"))?;
        if n > self.most {
            return Err(format!("{n} is more than {}", self.most));
        }
        Ok(n as u8)
    }
}

struct Arg {
    parser: Box<dyn AnyParser>,
}

fn main() {
    let args = [
        Arg { parser: Box::new(Text) },
        Arg { parser: Box::new(Ranged::<u8> { most: 9, of: PhantomData }) },
    ];
    for a in &args {
        for text in ["7", "70"] {
            match a.parser.clone_any().shown(text) {
                Ok(v) => println!("{v}"),
                Err(e) => println!("error: {e}"),
            }
        }
    }
}
