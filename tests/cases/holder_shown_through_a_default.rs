//! A trait's default method that hands `self`, which holds a `&mut`, on to another by value, as serde's `collect_str`.
use std::fmt::Display;

pub trait Target {
    fn add(&mut self, text: &str);
    fn used(&self) -> usize;
}

impl Target for String {
    fn add(&mut self, text: &str) {
        self.push_str(text);
    }
    fn used(&self) -> usize {
        self.len()
    }
}

pub struct Form<T: Target> {
    target: T,
    pairs: usize,
}

impl<T: Target> Form<T> {
    fn push(&mut self, name: &str, value: &str) {
        if self.target.used() > 0 {
            self.target.add("&");
        }
        self.target.add(name);
        self.target.add("=");
        self.target.add(value);
        self.pairs += 1;
    }
}

pub trait Serializer: Sized {
    type Ok;
    type Error;
    fn serialize_str(self, value: &str) -> Result<Self::Ok, Self::Error>;
    fn serialize_unit(self) -> Result<Self::Ok, Self::Error>;
    fn collect_str<V: ?Sized + Display>(self, value: &V) -> Result<Self::Ok, Self::Error> {
        self.serialize_str(&value.to_string())
    }
    fn collect_some<V: Display>(self, value: Option<V>) -> Result<Self::Ok, Self::Error> {
        match value {
            Some(v) => self.collect_str(&v),
            None => self.serialize_unit(),
        }
    }
}

pub struct Pair<'a, T: Target> {
    form: &'a mut Form<T>,
    name: &'a str,
}

impl<'a, T: Target> Serializer for Pair<'a, T> {
    type Ok = ();
    type Error = String;
    fn serialize_str(self, value: &str) -> Result<(), String> {
        self.form.push(self.name, value);
        Ok(())
    }
    fn serialize_unit(self) -> Result<(), String> {
        Err(format!("no value for {}", self.name))
    }
}

pub fn run() -> String {
    let mut form = Form { target: String::new(), pairs: 0 };
    let first = Pair { form: &mut form, name: "at" }.collect_str(&12.5);
    let second = Pair { form: &mut form, name: "by" }.serialize_str("me");
    let third = Pair { form: &mut form, name: "no" }.serialize_unit();
    let fourth = Pair { form: &mut form, name: "c" }.collect_str("d e");
    let fifth = Pair { form: &mut form, name: "n" }.collect_some(Some(7));
    let none: Option<i32> = None;
    let sixth = Pair { form: &mut form, name: "m" }.collect_some(none);
    format!("{first:?} {second:?} {third:?} {fourth:?} {fifth:?} {sixth:?} {} {}", form.target, form.pairs)
}
