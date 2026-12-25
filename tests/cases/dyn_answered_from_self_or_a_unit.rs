// A `&dyn` that is what `self` holds or a unit struct written where it is answered, as clap's
// ValueParser::any_value_parser.
trait Parse {
    fn parse(&self, text: &str) -> usize;
}

#[derive(Clone)]
struct Length;

#[derive(Clone)]
struct Words;

#[derive(Clone)]
struct Times(Vec<usize>);

impl Parse for Length {
    fn parse(&self, text: &str) -> usize {
        text.len()
    }
}

impl Parse for Words {
    fn parse(&self, text: &str) -> usize {
        text.split(' ').count()
    }
}

impl Parse for Times {
    fn parse(&self, text: &str) -> usize {
        text.len() * self.0.len()
    }
}

enum Parser {
    Length,
    Words,
    Other(Box<dyn Parse>),
}

impl Parser {
    fn parser(&self) -> &dyn Parse {
        match self {
            Parser::Length => &Length {},
            Parser::Words => &Words {},
            Parser::Other(o) => o.as_ref(),
        }
    }
}

fn main() {
    let all = [Parser::Length, Parser::Words, Parser::Other(Box::new(Times(vec![1, 2, 3])))];
    for p in &all {
        println!("{}", p.parser().parse("one two three"));
    }
}
