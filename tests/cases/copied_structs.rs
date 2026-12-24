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
    println!("{:?} {:?} {}", dot(Some(&token)), dot(None), token.inside.len());
}
