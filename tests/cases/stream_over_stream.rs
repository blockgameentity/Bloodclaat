// A stream over another, as winnow's LocatingSlice: its impl hands on the associated types of the inner one,
// whose checkpoint is a struct with a parameter that only its type names.
use std::marker::PhantomData;

pub trait Offset<Start = Self> {
    fn offset_from(&self, start: &Start) -> usize;
}

pub trait Stream: Offset<<Self as Stream>::Checkpoint> + std::fmt::Debug {
    type Token: std::fmt::Debug;
    type Slice: std::fmt::Debug;
    type Checkpoint: Offset + Clone + std::fmt::Debug;

    fn next_token(&mut self) -> Option<Self::Token>;
    fn next_slice(&mut self, offset: usize) -> Self::Slice;
    fn checkpoint(&self) -> Self::Checkpoint;
    fn reset(&mut self, checkpoint: &Self::Checkpoint);
}

#[derive(Copy, Clone)]
pub struct Checkpoint<T, S> {
    inner: T,
    stream: PhantomData<S>,
}

impl<T: std::fmt::Debug, S> std::fmt::Debug for Checkpoint<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner.fmt(f)
    }
}

impl<T, S> Checkpoint<T, S> {
    fn new(inner: T) -> Self {
        Checkpoint { inner, stream: PhantomData }
    }
}

impl<T: Offset, S> Offset<Checkpoint<T, S>> for Checkpoint<T, S> {
    fn offset_from(&self, start: &Checkpoint<T, S>) -> usize {
        self.inner.offset_from(&start.inner)
    }
}

impl Offset for &str {
    fn offset_from(&self, start: &Self) -> usize {
        start.len() - self.len()
    }
}

impl<'i> Offset<Checkpoint<&'i str, &'i str>> for &'i str {
    fn offset_from(&self, other: &Checkpoint<&'i str, &'i str>) -> usize {
        self.checkpoint().offset_from(other)
    }
}

impl<'i> Stream for &'i str {
    type Token = char;
    type Slice = &'i str;
    type Checkpoint = Checkpoint<Self, Self>;

    fn next_token(&mut self) -> Option<char> {
        let c = self.chars().next()?;
        *self = &self[c.len_utf8()..];
        Some(c)
    }
    fn next_slice(&mut self, offset: usize) -> &'i str {
        let (slice, next) = self.split_at(offset);
        *self = next;
        slice
    }
    fn checkpoint(&self) -> Self::Checkpoint {
        Checkpoint::new(*self)
    }
    fn reset(&mut self, checkpoint: &Self::Checkpoint) {
        *self = checkpoint.inner;
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Locating<I> {
    initial: I,
    input: I,
}

impl<I: Clone> Locating<I> {
    pub fn new(input: I) -> Self {
        Locating { initial: input.clone(), input }
    }
}

impl<I: Clone + Stream> Offset<<Locating<I> as Stream>::Checkpoint> for Locating<I> {
    fn offset_from(&self, other: &<Locating<I> as Stream>::Checkpoint) -> usize {
        self.checkpoint().offset_from(other)
    }
}

impl<I: Clone + Stream> Stream for Locating<I> {
    type Token = <I as Stream>::Token;
    type Slice = <I as Stream>::Slice;
    type Checkpoint = Checkpoint<I::Checkpoint, Self>;

    fn next_token(&mut self) -> Option<Self::Token> {
        self.input.next_token()
    }
    fn next_slice(&mut self, offset: usize) -> Self::Slice {
        self.input.next_slice(offset)
    }
    fn checkpoint(&self) -> Self::Checkpoint {
        Checkpoint::new(self.input.checkpoint())
    }
    fn reset(&mut self, checkpoint: &Self::Checkpoint) {
        self.input.reset(&checkpoint.inner);
    }
}

fn word(stream: &mut Locating<&str>) -> Option<(usize, String)> {
    let start = stream.initial.len() - stream.input.len();
    let len = stream.input.find(' ').unwrap_or(stream.input.len());
    if len == 0 {
        return None;
    }
    let word = stream.next_slice(len).to_string();
    let _ = stream.next_token();
    Some((start, word))
}

pub fn run() -> String {
    let mut out = String::new();
    let mut stream = Locating::new("one two three");
    let start = stream.checkpoint();
    while let Some((at, word)) = word(&mut stream) {
        out.push_str(&format!("{at} {word} {}\n", stream.offset_from(&start)));
    }
    stream.reset(&start);
    out.push_str(&format!("{:?} {:?}\n", stream.next_token(), stream.input));
    out
}
