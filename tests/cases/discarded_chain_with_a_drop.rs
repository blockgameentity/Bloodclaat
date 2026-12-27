//! A chain of setters on a value made on the spot, whose last answer nothing uses: the value ends there.
struct Line {
    text: String,
}

impl Line {
    fn new() -> Line {
        Line { text: String::new() }
    }
    fn add(&mut self, part: &str) -> &mut Self {
        self.text.push_str(part);
        self
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        println!("end {}", self.text);
    }
}

fn main() {
    Line::new().add("a").add("b");
    println!("between");
    Line::new().add("c");
    let n = Line::new().add("d").add("e").text.len();
    println!("{n}");
}
