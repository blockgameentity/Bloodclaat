// std's way from owned to boxed text, given to a type parameter as a fn pointer, as clap's parsers map by it, where
// another function of the same pointer type prints: the type is then no plain `fn` in Blood.
#[derive(Clone)]
struct Words(Vec<String>);

/// A parser that hands what it read to a function, as clap's `MapValueParser`.
#[derive(Clone)]
struct Mapped<P, F> {
    from: P,
    by: F,
}

impl Words {
    fn map<T, F: Fn(String) -> T + Clone>(self, by: F) -> Mapped<Words, F> { Mapped { from: self, by } }
}

impl<F: Fn(String) -> Box<str>> Mapped<Words, F> {
    fn read(&self, at: usize) -> Box<str> { (self.by)(self.from.0[at].clone()) }
}

fn quiet(words: Words) -> Mapped<Words, fn(String) -> Box<str>> { words.map(String::into_boxed_str) }

fn told(text: String) -> Box<str> {
    println!("told {text}");
    text.to_uppercase().into_boxed_str()
}

fn loud(words: Words) -> Mapped<Words, fn(String) -> Box<str>> { words.map(told) }

fn main() {
    let words = Words(vec!["one".to_string(), "two".to_string()]);
    let both = [quiet(words.clone()), loud(words)];
    for one in both.iter() { println!("{} {}", one.read(0), one.read(1)); }
}
