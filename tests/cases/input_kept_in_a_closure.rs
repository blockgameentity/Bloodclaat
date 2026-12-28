// `let input = self.input` in a closure called at once, for its `?`, while `self` is pointed at parts of the input for a call
// and back, as the XML reader of the AWS SDK reads the items of a list.
struct Limits {
    most: u32,
}

static SMALL: Limits = Limits { most: 50 };

struct Reader<'a> {
    input: &'a [u8],
    limits: Option<&'static Limits>,
    depth: u32,
}

impl<'a> Reader<'a> {
    fn within<R>(&mut self, sub: &'a [u8], f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.input, sub);
        let r = f(self);
        self.input = saved;
        r
    }

    fn part(input: &[u8], from: usize, end: usize) -> &[u8] {
        if from > end { b"" } else { &input[from..end] }
    }

    fn number(&mut self) -> Result<u32, String> {
        let text = std::str::from_utf8(self.input).map_err(|e| e.to_string())?;
        let n = text.trim().parse().map_err(|_| format!("no number: {text}"))?;
        if self.limits.is_some_and(|l| n > l.most) { Err(format!("{n} is too much")) } else { Ok(n) }
    }

    fn list(&mut self, consumer: &mut dyn FnMut(&mut Reader<'_>) -> Result<(), String>) -> Result<(), String> {
        self.depth += 1;
        let result = (|| -> Result<(), String> {
            let input = self.input;
            if input.is_empty() {
                return Err("nothing".to_string());
            }
            let mut from = 0;
            while from < input.len() {
                let end = input[from..].iter().position(|b| *b == b',').map_or(input.len(), |n| from + n);
                let sub = Self::part(input, from, end);
                self.within(sub, |this| consumer(this))?;
                from = end + 1;
            }
            Ok(())
        })();
        self.depth -= 1;
        result
    }
}

fn main() {
    for text in ["1, 22,3", "4,x,5", "7,88,9", ""] {
        let bytes = text.as_bytes().to_vec();
        let mut r = Reader { input: &bytes, limits: if text.starts_with('1') { None } else { Some(&SMALL) }, depth: 0 };
        let mut all = vec![];
        let done = r.list(&mut |item| {
            all.push(item.number()?);
            Ok(())
        });
        println!("{all:?} {done:?} {} {}", r.input.len(), r.depth);
    }
}
