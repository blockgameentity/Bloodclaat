//! What an `Option` within a variant holds, lent out of the function, as icu_locale_core's `ShortBoxSlice::single`:
//! the last arm answers nothing for the empty one too.
#[derive(Debug, Clone)]
enum Inner<T> {
    Few(Option<T>),
    Many(Box<[T]>),
}

#[derive(Debug, Clone)]
struct Short<T>(Inner<T>);

#[derive(Debug, Clone, PartialEq)]
struct Name {
    text: String,
    times: u32,
}

impl<T> Short<T> {
    fn single(&self) -> Option<&T> {
        match self.0 {
            Inner::Few(Some(ref v)) => Some(v),
            _ => None,
        }
    }

    fn first_of_few(&self) -> Option<&T> {
        match &self.0 {
            Inner::Few(Some(v)) => Some(v),
            _ => None,
        }
    }

    fn len(&self) -> usize {
        match &self.0 {
            Inner::Few(None) => 0,
            Inner::Few(_) => 1,
            Inner::Many(v) => v.len(),
        }
    }
}

fn name(text: &str) -> Name {
    Name { text: text.to_string(), times: text.len() as u32 }
}

fn main() {
    let all = [
        Short(Inner::Few(None)),
        Short(Inner::Few(Some(name("one")))),
        Short(Inner::Many(vec![name("a"), name("bc")].into_boxed_slice())),
    ];
    for s in &all {
        println!("{} {:?} {:?}", s.len(), s.single(), s.first_of_few().map(|n| n.times));
    }
    let numbers = Short(Inner::Few(Some(7u8)));
    println!("{:?} {:?}", numbers.single(), numbers.first_of_few().copied());
}
