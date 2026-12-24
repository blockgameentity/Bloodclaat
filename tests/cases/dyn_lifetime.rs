// `dyn` of a trait whose only parameters are lifetimes: the values behind it keep their writes.

trait Builder<'a> {
    fn push(&mut self, word: &'a str);
    fn built(&self) -> String;
}

struct Joined(String);
struct Counted {
    words: usize,
    bytes: usize,
}

impl<'a> Builder<'a> for Joined {
    fn push(&mut self, word: &'a str) {
        self.0.push_str(word);
        self.0.push('.');
    }
    fn built(&self) -> String {
        self.0.clone()
    }
}

impl<'a> Builder<'a> for Counted {
    fn push(&mut self, word: &'a str) {
        self.words += 1;
        self.bytes += word.len();
    }
    fn built(&self) -> String {
        format!("{} words, {} bytes", self.words, self.bytes)
    }
}

fn split<'a>(text: &'a str, out: &mut dyn Builder<'a>) {
    for word in text.split(' ') {
        out.push(word);
    }
}

fn main() {
    let text = String::from("one two three");
    let mut joined = Joined(String::new());
    let mut counted = Counted { words: 0, bytes: 0 };
    split(&text, &mut joined);
    split(&text, &mut counted);
    split(&text, &mut counted);
    println!("{}", joined.built());
    println!("{}", counted.built());

    let mut all: Vec<Box<dyn Builder<'_>>> = vec![Box::new(joined), Box::new(counted)];
    for b in &mut all {
        b.push("last");
    }
    for b in &all {
        println!("{}", b.built());
    }
}
