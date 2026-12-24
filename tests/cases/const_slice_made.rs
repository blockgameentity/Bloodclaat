//! A constant or static that is a slice whose length no literal array says: one a call answers, and
//! one that names another static's slice. Read through a type parameter, through the type, and by
//! name.
macro_rules! named {
    ($t:ident, $name:expr) => {
        struct $t;
        impl Named for $t {
            const SHORT_NAME: &'static [u8] = $name.as_bytes();
        }
    };
}

trait Named {
    const SHORT_NAME: &'static [u8];
}

named!(Alnum, "Alnum");
named!(Blank, "Blank!");

fn of<T: Named>() -> usize {
    T::SHORT_NAME.len()
}

pub static ALL: &[&str] = &["one", "two", "three"];
pub static DEFAULT: &[&str] = ALL;

const WORD: &[u8] = "word".as_bytes();

fn main() {
    println!("{} {}", of::<Alnum>(), of::<Blank>());
    println!("{:?} {}", Alnum::SHORT_NAME, Blank::SHORT_NAME[1]);
    let v = DEFAULT.to_vec();
    println!("{v:?} {}", DEFAULT.len());
    println!("{:?}", &WORD[1..]);
}
