// A tuple struct and a struct that hold themselves, each taken apart by a pattern on the struct.

struct Pair<T>(T, Option<Box<Pair<T>>>);

struct Token<S> {
    text: S,
    inside: Vec<Token<S>>,
}

fn first<T: Copy>(pair: &Pair<T>) -> T {
    let Pair(value, _) = pair;
    *value
}

impl Token<u32> {
    fn twice(&self) -> u32 {
        self.text * 2
    }
}

fn dot(token: Option<&Token<String>>) -> Option<&str> {
    match token {
        Some(Token { text, inside: _ }) if text != ".." => text.strip_prefix('.'),
        _ => None,
    }
}

fn main() {
    let pair = Pair(3u32, Some(Box::new(Pair(4, None))));
    println!("{} {}", first(&pair), pair.1.is_some());
    let token = Token { text: ".key".to_string(), inside: Vec::new() };
    let number = Token { text: 21u32, inside: Vec::new() };
    println!("{} {}", number.twice(), number.inside.len());
    println!("{:?} {:?} {}", dot(Some(&token)), dot(None), token.inside.len());
}
