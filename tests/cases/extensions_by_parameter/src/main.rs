// `http`'s `Extensions` in a type of the program's, whose methods put and get a value of any type.
use http::Extensions;
use std::marker::PhantomData;

#[derive(Default)]
struct Kept {
    values: Extensions,
}

impl Kept {
    fn insert<T: Send + Sync + Clone + 'static>(&mut self, value: T) {
        self.values.insert(value);
    }
    fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.values.get::<T>()
    }
}

struct Answer<B> {
    body: B,
    kept: Kept,
}

impl<B> Answer<B> {
    fn add<T: Send + Sync + Clone + 'static>(&mut self, value: T) {
        self.kept.insert(value);
    }
    fn extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.kept.get::<T>()
    }
}

#[derive(Clone, Copy, Debug)]
struct Skew(i64);

#[derive(Clone, Debug, PartialEq)]
struct Label {
    text: String,
    turns: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
struct Never;

struct Asked {
    answer: Option<Answer<String>>,
}

impl Asked {
    fn answer(&self) -> Option<&Answer<String>> {
        self.answer.as_ref()
    }
}

trait Judge {
    fn judge(&self, asked: &Asked) -> String;
}

struct BySkew<E> {
    of: PhantomData<E>,
}

impl<E: Default + std::fmt::Display> Judge for BySkew<E> {
    fn judge(&self, asked: &Asked) -> String {
        let Some(skew) = asked.answer().and_then(|a| a.extension::<Skew>()) else {
            return format!("no skew, {}", E::default());
        };
        if skew.0.abs() <= 10 {
            return format!("near by {}", skew.0);
        }
        format!("far: {skew:?}")
    }
}

fn main() {
    let number = BySkew::<u8> { of: PhantomData };
    let text = BySkew::<String> { of: PhantomData };
    let mut asked = Asked { answer: None };
    println!("{} | {}", number.judge(&asked), text.judge(&asked));

    asked.answer = Some(Answer { body: "body".to_string(), kept: Kept::default() });
    println!("{} | {}", number.judge(&asked), text.judge(&asked));

    for n in [4, -70] {
        // The second takes the place of the first.
        asked.answer.as_mut().unwrap().add(Skew(n));
        println!("{} | {}", number.judge(&asked), text.judge(&asked));
    }

    let answer = asked.answer().unwrap();
    println!("{:?}", answer.extension::<Label>());
    asked.answer.as_mut().unwrap().add(Label { text: "one".to_string(), turns: vec![1, 2] });
    let answer = asked.answer().unwrap();
    println!("{:?} {:?}", answer.extension::<Label>(), answer.extension::<Label>().map(|l| l.turns.len()));
    println!("{:?} in {}", answer.extension::<Never>().is_some(), answer.body);
    println!("{}", number.judge(&asked));
}
