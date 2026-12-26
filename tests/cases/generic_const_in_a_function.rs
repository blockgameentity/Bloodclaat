// A struct inside a method whose constant asks a question of the type it is given, as vsimd's matches_isa!.
trait Set: Copy + 'static {
    const ID: u32;
}

#[derive(Clone, Copy)]
struct Small;
#[derive(Clone, Copy)]
struct Large;
#[derive(Clone, Copy)]
struct Other;

impl Set for Small {
    const ID: u32 = 1;
}
impl Set for Large {
    const ID: u32 = 2;
}
impl Set for Other {
    const ID: u32 = 3;
}

const fn same<S: Set, U: Set>() -> bool {
    S::ID == U::ID
}

macro_rules! matches_set {
    ($self:ident, $first:ident $(| $other:ident)*) => {{
        struct Matches<S>(S);
        impl<S: Set> Matches<S> {
            const VALUE: bool = { same::<S, $first>() $(|| same::<S, $other>())* };
        }
        Matches::<$self>::VALUE
    }};
}

trait Vector: Set {
    fn width(self) -> u32 {
        if matches_set!(Self, Small | Other) {
            return 16;
        }
        if matches_set!(Self, Large) {
            return 32;
        }
        0
    }
}

impl Vector for Small {}
impl Vector for Large {}
impl Vector for Other {}

fn main() {
    println!("{} {} {}", Small.width(), Large.width(), Other.width());
}
