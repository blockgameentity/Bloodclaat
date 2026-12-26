// A type whose const parameter has a default, a constant of its own module, named without it in the
// signatures of traits, functions and fields of others. One of those has another constant of that name.
mod oid {
    const MAX: usize = 5;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Id<const N: usize = MAX> {
        pub bytes: [u8; N],
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Small<const N: usize = 2>(pub [u8; N]);

    impl Id {
        pub const fn of(first: u8) -> Self {
            let mut bytes = [0; MAX];
            bytes[0] = first;
            Id { bytes }
        }
    }
}

mod traits {
    use crate::oid::{Id, Small};

    pub const MAX: usize = 3;

    pub trait Known {
        const OID: Id;
    }

    pub trait DynKnown {
        fn oid(&self) -> Id;
        fn small(&self, from: Small) -> Small;
    }

    impl<T: Known> DynKnown for T {
        fn oid(&self) -> Id {
            T::OID
        }
        fn small(&self, from: Small) -> Small {
            Small([from.0[1], from.0[0]])
        }
    }

    pub struct Held {
        pub id: Option<Id>,
        pub short: [u8; MAX],
    }
}

use traits::{DynKnown, Held, Known};

struct Sha;

impl Known for Sha {
    const OID: oid::Id = oid::Id::of(7);
}

fn last(of: &oid::Id) -> u8 {
    of.bytes[of.bytes.len() - 1] + of.bytes.len() as u8
}

fn main() {
    let id = Sha.oid();
    println!("{:?} {} {:?}", id, last(&id), Sha.small(oid::Small([1, 2])));
    let held = Held { id: Some(id), short: [1; traits::MAX] };
    println!("{:?} {:?} {}", held.id, held.short, held.id == Some(Sha::OID));
    println!("{:?}", oid::Id::<1> { bytes: [4] });
}
