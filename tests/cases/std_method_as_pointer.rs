// A method of std's handed on as a function, as clap's value_parser! of Box<str>.
struct Mapped<F> {
    func: F,
}

struct Parser;

impl Parser {
    fn map<T, F: Fn(String) -> T + Clone>(self, func: F) -> Mapped<F> {
        Mapped { func }
    }
}

fn boxed() -> Mapped<fn(String) -> Box<str>> {
    Parser.map(String::into_boxed_str)
}

fn main() {
    let made = (boxed().func)("hi".to_string());
    println!("{made}");
}
