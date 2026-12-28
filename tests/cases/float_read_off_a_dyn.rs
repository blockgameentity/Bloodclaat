//@ gap: a `&mut self` method, Reader::float, on a dyn whose value lends `Plain.input`
// Readers behind a `dyn` that keep the bytes they are given: one lends them as they are, the other takes texts out of them.
trait Reader {
    fn float(&mut self) -> Result<f32, String>;
    fn left(&self) -> usize;
}

struct Plain<'a> {
    input: &'a [u8],
}

impl Reader for Plain<'_> {
    fn float(&mut self) -> Result<f32, String> {
        let (first, rest) = self.input.split_first().ok_or("empty")?;
        self.input = rest;
        Ok(*first as f32)
    }
    fn left(&self) -> usize {
        self.input.len()
    }
}

struct Words {
    words: Vec<String>,
}

impl Reader for Words {
    fn float(&mut self) -> Result<f32, String> {
        let word = self.words.pop().ok_or("empty")?;
        word.parse::<f32>().map_err(|e| e.to_string())
    }
    fn left(&self) -> usize {
        self.words.len()
    }
}

fn main() {
    let bytes = vec![7u8, 8];
    let mut all: Vec<Box<dyn Reader + '_>> = vec![Box::new(Plain { input: &bytes }), Box::new(Words { words: vec!["2.5".into(), "x".into()] })];
    for r in all.iter_mut() {
        println!("{:?} {:?} {:?} {}", r.float(), r.float(), r.float(), r.left());
    }
}
