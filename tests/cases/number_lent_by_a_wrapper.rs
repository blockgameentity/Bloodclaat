// A number lent by a wrapper of any type, read where a number is wanted: deranged's `Unsafe`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Unsafe<T>(T);

impl<T> Unsafe<T> {
    const unsafe fn new(value: T) -> Self {
        Self(value)
    }

    const fn get(&self) -> &T {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct RangedU16<const MIN: u16, const MAX: u16>(Unsafe<u16>);

impl<const MIN: u16, const MAX: u16> RangedU16<MIN, MAX> {
    const fn new(value: u16) -> Option<Self> {
        if value < MIN || value > MAX { None } else { Some(unsafe { Self(Unsafe::new(value)) }) }
    }

    const fn get(self) -> u16 {
        const { assert!(MIN <= MAX) }
        unsafe { std::hint::assert_unchecked(MIN <= *self.0.get() && *self.0.get() <= MAX) };
        *self.0.get()
    }

    const fn get_ref(&self) -> &u16 {
        self.0.get()
    }
}

struct Wide(Unsafe<i128>);

impl Wide {
    fn half(&self) -> i128 {
        *self.0.get() / 2
    }
}

fn main() {
    for n in [0, 1, 366, 367] {
        println!("{:?}", RangedU16::<1, 366>::new(n).map(|d| (d.get(), *d.get_ref() + 1)));
    }
    println!("{}", unsafe { Wide(Unsafe::new(-(1i128 << 100))) }.half());
    let text = unsafe { Unsafe::new(String::from("kept")) };
    println!("{} {}", text.get(), text.get().len());
}
