// `cloned` of an `Option<&T>` a method answers owns its value.
#[derive(Clone, Debug)]
struct Id(String);

struct Current(Option<Id>);

impl Current {
    fn id(&self) -> Option<&Id> {
        self.lent()
    }
    fn lent(&self) -> Option<&Id> {
        match &self.0 {
            Some(id) => Some(id),
            None => None,
        }
    }
    fn owned(&self) -> Option<Id> {
        self.lent().cloned()
    }
}

fn from_ref(c: &Current) -> Option<Id> {
    c.lent().cloned()
}

fn main() {
    let c = Current(Some(Id("a".to_string())));
    let none = Current(None);
    println!("{:?} {:?} {:?}", c.owned(), from_ref(&c), from_ref(&none));
    let kept: Option<Id> = c.lent().cloned();
    drop(c);
    println!("{kept:?}");
}
