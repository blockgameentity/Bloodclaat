// A test given by value and lent to `Option::filter` and to a guard, as icu_locale_core's
// `ShortBoxSlice::retain` without `alloc`.
#[derive(Debug)]
enum Inner<T> {
    ZeroOne(Option<T>),
    Two([T; 2]),
}

impl<T> Default for Inner<T> {
    fn default() -> Self {
        Inner::ZeroOne(None)
    }
}

#[derive(Debug)]
struct Short<T>(Inner<T>);

impl<T> Short<T> {
    fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> bool,
    {
        use Inner::*;
        match core::mem::take(&mut self.0) {
            ZeroOne(Some(one)) if f(&one) => self.0 = ZeroOne(Some(one)),
            ZeroOne(_) => self.0 = ZeroOne(None),
            Two([first, second]) => {
                *self = match (Some(first).filter(&mut f), Some(second).filter(&mut f)) {
                    (None, None) => Short(ZeroOne(None)),
                    (None, Some(x)) | (Some(x), None) => Short(ZeroOne(Some(x))),
                    (Some(f), Some(s)) => Short(Two([f, s])),
                }
            }
        };
    }
}

fn main() {
    let mut a = Short(Inner::Two([1u32, 2]));
    a.retain(|x| *x > 0);
    println!("{a:?}");
    a.retain(|x| *x > 1);
    println!("{a:?}");
    a.retain(|x| *x > 5);
    println!("{a:?}");
    let mut b = Short(Inner::ZeroOne(Some(9u32)));
    let mut seen = 0;
    b.retain(|x| { seen += 1; *x == 9 });
    println!("{b:?} {seen}");
}
