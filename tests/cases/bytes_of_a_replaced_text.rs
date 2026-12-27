//! Bytes read of a text that a struct keeps, held while the field is pointed elsewhere.
#[derive(Clone)]
pub struct Texts<'a> {
    text: &'a str,
}

impl<'a> Texts<'a> {
    fn cut(&mut self) -> Vec<u8> {
        let all = self.text.as_bytes();
        self.text = &self.text[1..];
        all.to_vec()
    }
    fn count(&mut self) -> usize {
        let all = self.text.as_bytes();
        self.text = "";
        all.iter().map(|b| *b as usize).sum()
    }
}

impl<'a> Iterator for Texts<'a> {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        if self.text.is_empty() {
            return None;
        }
        let (head, tail) = self.text.as_bytes().split_at(1);
        self.text = std::str::from_utf8(tail).unwrap();
        Some(String::from_utf8_lossy(head).into_owned())
    }
}

pub fn run() -> String {
    let made = String::from("hello there, a long text that is kept on the heap");
    let mut t = Texts { text: &made };
    let a = t.cut().len();
    let first = t.cut();
    let some: Vec<String> = t.clone().take(3).collect();
    format!("{a} {:?} {:?} {}", &first[..4], some, t.count())
}
