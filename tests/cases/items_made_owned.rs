//! Lists of items that lend a text, made into items that own it.
#[derive(Clone, Debug)]
enum Lent<'a> {
    Text(&'a str),
    Number(u8),
    All(&'a [Lent<'a>]),
    Maybe(&'a Lent<'a>),
    Owned(Vec<Lent<'a>>),
}
#[derive(Clone, Debug, PartialEq)]
enum Kept {
    Text(Box<str>),
    Number(u8),
    All(Box<[Kept]>),
    Maybe(Box<Kept>),
}
impl From<Lent<'_>> for Kept {
    fn from(item: Lent<'_>) -> Self {
        (&item).into()
    }
}
impl From<&Lent<'_>> for Kept {
    fn from(item: &Lent<'_>) -> Self {
        match item {
            Lent::Text(t) => Kept::Text((*t).to_owned().into_boxed_str()),
            Lent::Number(n) => Kept::Number(*n),
            Lent::All(items) => Kept::All(items.iter().cloned().map(Into::into).collect()),
            Lent::Maybe(item) => Kept::Maybe(Box::new((*item).into())),
            Lent::Owned(items) => Kept::All(items.iter().cloned().map(Into::into).collect()),
        }
    }
}
impl<'a> Lent<'a> {
    fn into_owned(self) -> Lent<'static> {
        match self {
            Lent::Number(n) => Lent::Number(n),
            Lent::Owned(items) => Lent::Owned(items.into_iter().map(|i| i.into_owned()).collect()),
            _ => Lent::Text("other"),
        }
    }
}
fn one_or_all<'a>(items: Vec<Lent<'a>>) -> Lent<'a> {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item,
        Err(items) => Lent::Owned(items),
    }
}
fn one_or_all_owned(items: Vec<Lent<'_>>) -> Lent<'static> {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item.into_owned(),
        Err(items) => Lent::Owned(items.into_iter().map(|i| i.into_owned()).collect()),
    }
}
fn component(c: u8) -> Result<Lent<'static>, u8> {
    Ok(match c {
        b'%' => Lent::Text("%"),
        b'n' => Lent::Number(1),
        _ => return Err(c),
    })
}
pub fn run() -> String {
    let text = String::from("abc");
    let inner = [Lent::Text(&text[1..]), Lent::Number(4)];
    let a: Kept = Lent::All(&inner).into();
    let b: Kept = (&Lent::Maybe(&inner[0])).into();
    let d = one_or_all_owned(vec![Lent::Number(1), Lent::Number(2)]);
    let e = one_or_all_owned(vec![Lent::Number(7)]);
    format!(
        "{a:?} {b:?} {d:?} {e:?} {:?} {:?}",
        component(b'%'),
        component(b'z')
    )
}
