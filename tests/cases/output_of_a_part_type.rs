// A trait whose methods take what a type of its own yields under another trait, answered by a block that
// names both types, as icu_properties' `NamedEnumeratedProperty` over
// yoke's `Yokeable`. A macro writes the blocks alike: only the constant each takes says whose a body is.
pub trait Held<'a>: 'static {
    type Output: 'a;
    fn turn(&'a self) -> &'a Self::Output;
}

pub trait Lookup {
    fn size(&self, at: usize) -> usize;
}

pub trait Named: Copy {
    #[doc(hidden)]
    type Long: 'static + for<'a> Held<'a, Output = Self::LongLent<'a>> + Lookup;
    #[doc(hidden)]
    type LongLent<'a>: Lookup;
    #[doc(hidden)]
    fn long(stat: &'static Self::LongLent<'static>) -> &'static Self::Long;
    #[doc(hidden)]
    fn same<'a>(stat: &'a <Self::Long as Held<'a>>::Output) -> &'a Self::LongLent<'a>;
    const NAMES: &'static str;}

#[derive(Debug, Clone, PartialEq)]
pub struct Linear<'data> {
    names: std::borrow::Cow<'data, [String]>,
}

const _: () = {
    impl<'a> Held<'a> for Linear<'static> {
        type Output = Linear<'a>;
        fn turn(&'a self) -> &'a Linear<'a> {
            self
        }
    }
};

impl Lookup for Linear<'_> {
    fn size(&self, at: usize) -> usize {
        self.names.get(at).map_or(0, |n| n.len())
    }
}

pub struct Baked;
impl Baked {
    const SCRIPTS: &'static str = "Latin, Greek";
    const JOININGS: &'static str = "Left, Right";
}

#[derive(Clone, Copy, Debug)]
pub struct Script(pub u8);
#[derive(Clone, Copy, Debug)]
pub struct Joining(pub u8);

macro_rules! named {
    ($t:ident, $names:ident) => {
        impl Named for $t {
            type Long = Linear<'static>;
            type LongLent<'a> = Linear<'a>;
            fn long(kept: &'static Linear<'static>) -> &'static Linear<'static> {
                kept
            }
            fn same<'a>(yoked: &'a Linear<'a>) -> &'a Self::LongLent<'a> {
                yoked
            }
            const NAMES: &'static str = Baked::$names;
        }
    };
}

named!(Script, SCRIPTS);
named!(Joining, JOININGS);

fn size_of<T: Named>(names: &T::Long, at: usize) -> usize {
    let lent = T::same(names.turn());
    lent.size(at)
}

fn main() {
    let names = Linear { names: std::borrow::Cow::Owned(vec!["Latin".to_string(), "Greek".to_string()]) };
    println!("{} {}", size_of::<Script>(&names, 1), size_of::<Script>(&names, 4));
    println!("{} {:?}", size_of::<Joining>(&names, 0), Joining(1));
    println!("{:?} {:?}", Script::NAMES, Joining::NAMES);
}
