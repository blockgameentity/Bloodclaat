//! An item of a listed `I: IntoIterator`, as `I::Item`, handed to a function that is copied per type
//! from a trait's default method, as serde's `collect_seq` hands its items to `serialize_element`:
//! what a list gives by value and what a lent list or slice lends.
struct Shown(String);

impl From<i64> for Shown {
    fn from(n: i64) -> Shown {
        Shown(format!("<owned {n}>"))
    }
}

impl From<&i64> for Shown {
    fn from(n: &i64) -> Shown {
        Shown(format!("<lent {n}>"))
    }
}

fn shown<T: Into<Shown> + Clone>(t: &T) -> String {
    let w: Shown = t.clone().into();
    w.0
}

trait Writer: Sized {
    fn open(&self) -> String;

    fn collect<I>(self, iter: I) -> String
    where
        I: IntoIterator,
        <I as IntoIterator>::Item: Into<Shown> + Clone,
    {
        let mut out = self.open();
        for item in iter {
            out.push_str(&shown::<I::Item>(&item));
        }
        out
    }
}

struct Plain;

impl Writer for Plain {
    fn open(&self) -> String {
        String::from("plain ")
    }
}

fn main() {
    let numbers = vec![-1i64, 3];
    println!("{}", Plain.collect(vec![1i64, 2]));
    println!("{}", Plain.collect(&numbers));
    println!("{}", Plain.collect(numbers.as_slice()));
    println!("{}", Plain.collect([7i64, 8]));
}
