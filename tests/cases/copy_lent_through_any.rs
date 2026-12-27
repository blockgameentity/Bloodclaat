// A small `Copy` value kept as a `dyn Any`, read through two getters inside `and_then`, in an impl that is written once per type.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;

#[derive(Clone, Copy, Debug)]
struct Skew(i64);

#[derive(Clone, Copy, Debug)]
struct Offset(Skew);

#[derive(Clone, Debug, PartialEq)]
struct Label(String);

#[derive(Default)]
struct Extras {
    kept: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Extras {
    fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.kept.get(&TypeId::of::<T>()).and_then(|b| (&**b as &(dyn Any + 'static)).downcast_ref())
    }
    fn insert<T: Send + Sync + 'static>(&mut self, value: T) {
        self.kept.insert(TypeId::of::<T>(), Box::new(value));
    }
}

#[derive(Default)]
struct Answer {
    extras: Extras,
}

impl Answer {
    fn extra<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.extras.get::<T>()
    }
}

struct Asked {
    answer: Option<Answer>,
    failed: Option<Box<dyn Any + Send + Sync>>,
}

impl Asked {
    fn answer(&self) -> Option<&Answer> {
        self.answer.as_ref()
    }
}

trait Coded {
    fn code(&self) -> Option<&str>;
}

#[derive(Debug)]
struct Late;
#[derive(Debug)]
struct Denied(String);

impl fmt::Display for Late {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "late")
    }
}
impl fmt::Display for Denied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "denied: {}", self.0)
    }
}
impl Error for Late {}
impl Error for Denied {}
impl Coded for Late {
    fn code(&self) -> Option<&str> {
        Some("TooLate")
    }
}
impl Coded for Denied {
    fn code(&self) -> Option<&str> {
        if self.0.is_empty() { None } else { Some(&self.0) }
    }
}

trait Judge {
    fn judge(&self, asked: &Asked) -> String;
}

struct ByOffset<E> {
    of: PhantomData<E>,
}

impl<E: Coded + Error + Send + Sync + 'static> Judge for ByOffset<E> {
    fn judge(&self, asked: &Asked) -> String {
        let Some(offset) = asked.answer().and_then(|a| a.extra::<Offset>()) else {
            return "no offset".to_string();
        };
        if offset.0.0.abs() < 10 {
            return format!("near: {:?}", offset);
        }
        let code = match &asked.failed {
            Some(e) => (&**e as &(dyn Any + 'static)).downcast_ref::<E>().and_then(|e| e.code()),
            None => return "far, and no failure".to_string(),
        };
        match code {
            Some(code) => format!("far by {}: {code}", offset.0.0),
            None => "far, no code".to_string(),
        }
    }
}

fn label(asked: &Asked) -> Option<&Label> {
    asked.answer().and_then(|a| a.extra::<Label>())
}

fn main() {
    let late = ByOffset::<Late> { of: PhantomData };
    let denied = ByOffset::<Denied> { of: PhantomData };
    let judges: [(&str, &dyn Judge); 2] = [("late", &late), ("denied", &denied)];
    let mut asked = Asked { answer: None, failed: None };
    for (name, j) in judges {
        println!("{name}: {}", j.judge(&asked));
    }
    for (n, failed) in [(3, None), (-40, None), (-40, Some("Skewed")), (50, Some(""))] {
        let mut answer = Answer::default();
        answer.extras.insert(Offset(Skew(n)));
        answer.extras.insert(Label(format!("at {n}")));
        asked = Asked { answer: Some(answer), failed: failed.map(|s: &str| Box::new(Denied(s.to_string())) as _) };
        for (name, j) in judges {
            println!("{name}: {}", j.judge(&asked));
        }
        println!("{:?}", label(&asked));
    }
    asked.failed = Some(Box::new(Late));
    println!("{}", late.judge(&asked));
}
