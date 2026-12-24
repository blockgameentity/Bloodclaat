#[derive(Clone, Copy, Debug)]
enum Action {
    Set,
    Append,
}

#[derive(Clone, Debug)]
struct Parser {
    name: String,
}

struct Arg {
    action: Option<Action>,
    parser: Option<Parser>,
    allow: bool,
}

impl Arg {
    fn action(&self) -> &Action {
        const DEFAULT: Action = Action::Set;
        self.action.as_ref().unwrap_or(&DEFAULT)
    }

    fn parser(&self) -> &Parser {
        if let Some(parser) = self.parser.as_ref() {
            parser
        } else {
            static DEFAULT: Parser = Parser { name: String::new() };
            &DEFAULT
        }
    }

    fn external(&self) -> Option<&Parser> {
        match self.parser.as_ref() {
            Some(parser) => Some(parser),
            None => {
                if self.allow {
                    static DEFAULT: Parser = Parser { name: String::new() };
                    Some(&DEFAULT)
                } else {
                    None
                }
            }
        }
    }
}

fn main() {
    let a = Arg { action: Some(Action::Append), parser: Some(Parser { name: "u8".to_string() }), allow: true };
    let b = Arg { action: None, parser: None, allow: true };
    for arg in [&a, &b] {
        println!("{:?} {:?} {:?}", arg.action(), arg.parser(), arg.external());
        println!("{}", arg.parser().name.len());
    }
}
