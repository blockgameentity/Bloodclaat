//! The parser and the traits of the case.
use std::fmt::Debug;
use std::marker::PhantomData;

pub trait Named: Sized + Clone + Debug + 'static {
    fn all() -> &'static [Self];
    fn label(&self) -> &'static str;
}

pub trait Typed: Clone {
    type Value;
    fn parse_typed(&self, word: &str) -> Option<Self::Value>;

    fn parse_again(&self, word: &str) -> Option<Self::Value> {
        self.parse_typed(word)
    }
}

#[derive(Debug)]
pub struct EnumParser<E: Named>(pub PhantomData<E>);

impl<E: Named> Clone for EnumParser<E> {
    fn clone(&self) -> Self {
        EnumParser(PhantomData)
    }
}

impl<E: Named> Typed for EnumParser<E> {
    type Value = E;

    fn parse_typed(&self, word: &str) -> Option<E> {
        for e in E::all() {
            if e.label() == word {
                return Some(e.clone());
            }
        }
        None
    }
}

pub trait AnyParser {
    fn count(&self) -> usize;
    fn told(&self, word: &str) -> String;
    fn parse_typed(&self, word: &str) -> String;
    fn parse_again(&self, word: &str) -> String;
}

impl<T, P> AnyParser for P
where
    T: Debug + 'static,
    P: Typed<Value = T>,
{
    fn count(&self) -> usize {
        1
    }

    fn told(&self, word: &str) -> String {
        println!("told {word}");
        let value = match Typed::parse_typed(self, word) {
            Some(value) => value,
            None => return format!("no {word}"),
        };
        format!("told {value:?}")
    }

    fn parse_typed(&self, word: &str) -> String {
        println!("parse {word}");
        let value = match Typed::parse_typed(self, word) {
            Some(value) => value,
            None => return format!("no {word}"),
        };
        format!("{value:?}")
    }

    fn parse_again(&self, word: &str) -> String {
        match Typed::parse_again(self, word) {
            Some(value) => format!("{value:?}"),
            None => format!("no {word}"),
        }
    }
}
