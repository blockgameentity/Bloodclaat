// The items of a list that is lent or its own, copied one by one into builders, as aws-smithy lists its auth schemes. And the front
// of what a reader within a limit has, as bytes' `Take::chunk`.
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq)]
struct Id { name: Cow<'static, str> }
#[derive(Debug)]
struct Choice { id: Id }
#[derive(Default)]
struct Builder { id: Option<Id> }
impl Builder {
    fn id(mut self, id: Id) -> Self { self.id = Some(id); self }
    fn build(self) -> Result<Choice, String> { Ok(Choice { id: self.id.ok_or("no id")? }) }
}
struct Known { ids: Vec<Id> }
impl Known {
    fn ids(&self, all: bool) -> Result<Cow<'_, [Id]>, String> {
        if all { Ok(Cow::Borrowed(&self.ids)) } else { Ok(Cow::Owned(self.ids[..1].to_vec())) }
    }
    fn choices(&self, all: bool) -> Result<Vec<Choice>, String> {
        self.ids(all).map(|ids| ids.iter().cloned().map(|id| Builder::default().id(id).build().expect("an id")).collect::<Vec<_>>())
    }
}

trait Source { fn chunk(&self) -> &[u8]; fn advance(&mut self, n: usize); }
struct Bytes { all: Vec<u8>, at: usize }
impl Source for Bytes { fn chunk(&self) -> &[u8] { &self.all[self.at..] } fn advance(&mut self, n: usize) { self.at += n; } }
struct Limited<T> { inner: T, limit: usize }
impl<T: Source> Source for Limited<T> {
    fn chunk(&self) -> &[u8] { let bytes = self.inner.chunk(); &bytes[..std::cmp::min(bytes.len(), self.limit)] }
    fn advance(&mut self, n: usize) { self.inner.advance(n); self.limit -= n; }
}
fn sum<S: Source>(source: &mut S) -> u32 {
    let mut sum = 0;
    while !source.chunk().is_empty() { sum = sum * 10 + source.chunk()[0] as u32; source.advance(1); }
    sum
}

fn main() {
    let known = Known { ids: vec![Id { name: Cow::Borrowed("sigv4") }, Id { name: Cow::Owned(format!("no{}", "Auth")) }] };
    println!("{:?}\n{:?}", known.choices(true), known.choices(false));
    println!("{:?}", known.ids);
    let mut limited = Limited { inner: Bytes { all: vec![1, 2, 3, 4], at: 1 }, limit: 2 };
    println!("{:?} {}", limited.chunk(), limited.chunk().len());
    println!("{} {:?}", sum(&mut limited), limited.inner.chunk());
}
