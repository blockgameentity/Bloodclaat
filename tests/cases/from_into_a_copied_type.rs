// `From` for a generic type that holds itself, and so is written once per argument: from a loan of
// another such type, as aws-smithy's views of an `InterceptorContext`, by value, and through `?`.
use std::fmt::Debug;

#[derive(Debug)]
struct Context<I, O = String> {
    input: Option<I>,
    output: Option<O>,
    before: Vec<Context<I, O>>,
}

#[derive(Debug)]
struct Before<'a, I, O = String> {
    inner: &'a Context<I, O>,
}

impl<'a, I, O> From<&'a Context<I, O>> for Before<'a, I, O> {
    fn from(inner: &'a Context<I, O>) -> Self { Self { inner } }
}

impl<I, O> Before<'_, I, O> {
    fn input(&self) -> &I { self.inner.input.as_ref().expect("an input") }
    fn rounds(&self) -> usize { self.inner.before.len() }
}

impl<I, O> From<I> for Context<I, O> {
    fn from(input: I) -> Self { Context { input: Some(input), output: None, before: Vec::new() } }
}

#[derive(Debug)]
enum Failure<E> {
    Of(E),
    Nested(Vec<Failure<E>>),
}

impl<E> From<E> for Failure<E> {
    fn from(e: E) -> Self { Failure::Of(e) }
}

fn number(s: &str) -> Result<i32, Failure<std::num::ParseIntError>> { Ok(s.parse::<i32>()?) }

fn show<I: Debug>(c: &Context<I>) -> String {
    let view = Before::from(c);
    format!("{:?} after {}", view.input(), view.rounds())
}

pub fn run() -> String {
    let mut out = String::new();
    let mut words: Context<String> = Context::from("first".to_string());
    words.before.push(Context { input: None, output: Some("old".to_string()), before: vec![] });
    out += &format!("{}\n", show(&words));
    words.output = Some("done".to_string());
    out += &format!("{:?}\n", words);
    let mut count: Context<u8, i64> = 7u8.into();
    count.output = Some(-1);
    let view: Before<u8, i64> = (&count).into();
    out += &format!("{} {} {:?}\n", view.input(), view.rounds(), view);
    out += &format!("{:?} {:?}\n", number("12"), number("x"));
    out += &format!("{:?}\n", Failure::Nested(vec![Failure::from(1u8), 2u8.into()]));
    out
}
