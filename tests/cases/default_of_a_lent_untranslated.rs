//@ gap: RawBorrow
// The `Default` of a reference that calls what is not translated, as icu_provider's
// `DataMarkerAttributes`: what stands for the call lends, and the default answers a value.
#[derive(Debug, PartialEq, Eq)]
#[repr(transparent)]
struct Attributes {
    value: str,
}

impl Attributes {
    const fn empty() -> &'static Self {
        unsafe { &*("" as *const str as *const Self) }
    }
}

impl Default for &Attributes {
    fn default() -> Self {
        Attributes::empty()
    }
}

fn main() {
    let none: &Attributes = Default::default();
    println!("{}", none.value.len());
}
