//! The `Extensions` of both versions of `http` in one struct, as aws-smithy-runtime-api's requests keep them: what is put in
//! goes into both, and is taken out as one or the other where they hold as many. Also what else is done with one.
use http::Extensions as New;
use older::Extensions as Old;

#[derive(Default)]
struct Both {
    old: Old,
    new: New,
}

#[derive(Debug)]
struct Uneven;

impl Both {
    fn insert<T: Send + Sync + Clone + 'static>(&mut self, value: T) {
        self.new.insert(value.clone());
        self.old.insert(value);
    }
    fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.new.get::<T>()
    }
}

impl From<Old> for Both {
    fn from(old: Old) -> Self {
        Self { old, new: Default::default() }
    }
}

impl From<New> for Both {
    fn from(new: New) -> Self {
        Self { old: Default::default(), new }
    }
}

impl TryFrom<Both> for Old {
    type Error = Uneven;
    fn try_from(value: Both) -> Result<Self, Self::Error> {
        if value.new.len() > value.old.len() { Err(Uneven) } else { Ok(value.old) }
    }
}

impl TryFrom<Both> for New {
    type Error = Uneven;
    fn try_from(value: Both) -> Result<Self, Self::Error> {
        if value.old.len() > value.new.len() { Err(Uneven) } else { Ok(value.new) }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Skew(i64);

#[derive(Clone, Debug)]
struct Label {
    text: String,
}

fn main() {
    let mut both = Both::default();
    both.insert(Skew(3));
    both.insert(Label { text: "one".to_string() });
    both.insert(Skew(4));
    println!("{:?} {:?}", both.get::<Skew>(), both.get::<Label>().map(|l| l.text.len()));
    println!("{:?}", both.old);
    let old: Result<Old, Uneven> = both.try_into();
    let mut old = old.unwrap();
    println!("{} {:?}", old.len(), old.get::<Skew>());
    println!("{:?} {:?}", old.remove::<Skew>(), old.remove::<Skew>());
    println!("{} {}", old.len(), old.is_empty());

    let back = Both::from(old);
    println!("{:?}", back.get::<Label>().is_some());
    let new: Result<New, Uneven> = back.try_into();
    println!("{:?}", new.is_err());

    let mut one = New::new();
    one.insert(Skew(1));
    let mut two = New::new();
    two.insert(Skew(2));
    two.insert(Label { text: "two".to_string() });
    let copy = one.clone();
    println!("{:?}", two.get::<Label>().map(|l| &l.text));
    one.extend(two);
    println!("{} {:?} {:?}", one.len(), one.get::<Skew>(), copy.get::<Skew>());
    let mut whole: Both = one.into();
    println!("{} {}", whole.new.len(), whole.old.len());
    whole.new.clear();
    println!("{} {:?}", whole.new.is_empty(), whole.get::<Label>().map(|l| &l.text));
}
