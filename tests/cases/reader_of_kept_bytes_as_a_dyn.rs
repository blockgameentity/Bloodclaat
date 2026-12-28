// A reader that points itself at parts of its input for a call and back keeps the bytes; made by a trait's method and seen as
// a `Box<dyn>` through a blanket impl, as the XML codec of the AWS SDK.
use std::sync::Arc;

trait Reader {
    fn number(&mut self) -> Result<u32, String>;
    fn all(&mut self, each: &mut dyn FnMut(u32)) -> Result<(), String>;
}

trait Codec {
    type Reader<'a>: Reader + 'a;
    fn reader<'a>(&self, input: &'a [u8]) -> Self::Reader<'a>;
}

trait DynCodec {
    fn reader<'a>(&self, input: &'a [u8]) -> Box<dyn Reader + 'a>;
}

impl<C: Codec + 'static> DynCodec for C {
    fn reader<'a>(&self, input: &'a [u8]) -> Box<dyn Reader + 'a> {
        Box::new(<C as Codec>::reader(self, input))
    }
}

#[derive(Clone, Debug)]
struct Settings {
    base: u32,
}

struct Lists {
    settings: Arc<Settings>,
}

struct Limits {
    most: u32,
}

static SMALL: Limits = Limits { most: 50 };

struct ListReader<'a> {
    input: &'a [u8],
    limits: Option<&'static Limits>,
    settings: Arc<Settings>,
}

impl<'a> ListReader<'a> {
    fn new(input: &'a [u8], settings: Arc<Settings>) -> Self {
        ListReader { input, limits: if settings.base == 16 { Some(&SMALL) } else { None }, settings }
    }

    fn within<R>(&mut self, sub: &'a [u8], f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.input, sub);
        let r = f(self);
        self.input = saved;
        r
    }

    fn part(input: &[u8], from: usize, end: usize) -> &[u8] {
        if from > end { b"" } else { &input[from..end] }
    }
}

impl Reader for ListReader<'_> {
    fn number(&mut self) -> Result<u32, String> {
        let text = std::str::from_utf8(self.input).map_err(|e| e.to_string())?;
        let n = u32::from_str_radix(text.trim(), self.settings.base).map_err(|_| format!("{}: no number: {text}", self.settings.base))?;
        if self.limits.is_some_and(|l| n > l.most) { Err(format!("{n} is too much")) } else { Ok(n) }
    }

    fn all(&mut self, each: &mut dyn FnMut(u32)) -> Result<(), String> {
        let input = self.input;
        let mut from = 0;
        while from < input.len() {
            let end = input[from..].iter().position(|b| *b == b',').map_or(input.len(), |n| from + n);
            let sub = Self::part(input, from, end);
            let n = self.within(sub, |this| this.number())?;
            each(n);
            from = end + 1;
        }
        Ok(())
    }
}

impl Lists {
    fn reader_of<'a>(&self, input: &'a [u8]) -> ListReader<'a> {
        ListReader::new(input, Arc::clone(&self.settings))
    }
}

impl Codec for Lists {
    type Reader<'a> = ListReader<'a>;
    fn reader<'a>(&self, input: &'a [u8]) -> ListReader<'a> {
        ListReader::new(input, Arc::clone(&self.settings))
    }
}

fn main() {
    let codec: Box<dyn DynCodec> = Box::new(Lists { settings: Arc::new(Settings { base: 10 }) });
    for text in ["1, 22,3", "4,x,5", "7,88", ""] {
        let bytes = text.as_bytes().to_vec();
        let mut r = codec.reader(&bytes);
        let mut found = vec![];
        let done = r.all(&mut |n| found.push(n));
        println!("{found:?} {done:?} {:?}", r.number());
        let mut small = Lists { settings: Arc::new(Settings { base: 16 }) }.reader_of(&bytes);
        println!("{:?}", small.number());
    }
}
