// The iterator of a `[T; 2]` held in an enum and moved on where it lies, as icu_locale_core's
// `ShortBoxSliceIntoIter` without `alloc`.
#[derive(Debug, Clone)]
enum Inner<T> {
    ZeroOne(Option<T>),
    Two([T; 2]),
}

#[derive(Debug, Clone)]
struct Short<T>(Inner<T>);

struct ShortIter<T>(IterInner<T>);

enum IterInner<T> {
    ZeroOne(Option<T>),
    Two(core::array::IntoIter<T, 2>),
}

impl<T> Iterator for ShortIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        match &mut self.0 {
            IterInner::ZeroOne(option) => option.take(),
            IterInner::Two(items) => items.next(),
        }
    }
}

impl<T> IntoIterator for Short<T> {
    type Item = T;
    type IntoIter = ShortIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        match self.0 {
            Inner::ZeroOne(option) => ShortIter(IterInner::ZeroOne(option)),
            Inner::Two(items) => ShortIter(IterInner::Two(items.into_iter())),
        }
    }
}

fn main() {
    let two = Short(Inner::Two([3u32, 4]));
    for x in two.clone() {
        println!("{x}");
    }
    let mut it = two.into_iter();
    println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());
    let mut one = Short(Inner::ZeroOne(Some(String::from("a")))).into_iter();
    println!("{:?} {:?}", one.next(), one.next());
}
