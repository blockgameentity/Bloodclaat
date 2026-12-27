// A function that answers one enum for the variants of another, or a view of its fields, takes no
// pinned value apart: it is written and called like any other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Word,
    Count,
}

pub trait Kinded {
    fn kind(&self) -> Kind;
}

pub enum Token {
    Word(String),
    Count(u32),
}

impl Kinded for Token {
    fn kind(&self) -> Kind {
        match self {
            Token::Word(_) => Kind::Word,
            Token::Count(_) => Kind::Count,
        }
    }
}

#[derive(Debug)]
pub enum Lent<'a> {
    Word(&'a str),
    Count(&'a u32),
}

impl Token {
    fn own_kind(&self) -> Kind {
        match self {
            Token::Word(_) => Kind::Word,
            Token::Count(_) => Kind::Count,
        }
    }

    fn lent(&self) -> Lent<'_> {
        match self {
            Token::Word(word) => Lent::Word(word),
            Token::Count(count) => Lent::Count(count),
        }
    }
}

fn kinds<T: Kinded>(all: &[T]) -> Vec<Kind> {
    all.iter().map(|t| t.kind()).collect()
}

pub fn run() -> String {
    let all = [Token::Word("a".to_string()), Token::Count(4), Token::Word("b".to_string())];
    let words = all.iter().filter(|t| t.own_kind() == Kind::Word).count();
    let lent: Vec<String> = all.iter().map(|t| format!("{:?}", t.lent())).collect();
    format!("{:?} {words} {:?} {}", kinds(&all), all[1].kind(), lent.join(" "))
}
