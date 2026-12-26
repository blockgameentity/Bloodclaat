// The bytes of whichever variant it is, lent out of a match whose binding has the name of a crate, as
// `digest` beside the crate `digest`: the binding is written under another name.
#[derive(Debug, Clone, PartialEq)]
pub enum Hash {
    Short([u8; 2]),
    Long([u8; 4]),
    Boxed(Box<[u8; 3]>),
}

impl Hash {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Short(named_as_the_crate) => named_as_the_crate,
            Self::Long(named_as_the_crate) => named_as_the_crate,
            Self::Boxed(named_as_the_crate) => named_as_the_crate.as_ref(),
        }
    }

    pub fn first(&self) -> u8 {
        match self {
            Self::Short(named_as_the_crate) => named_as_the_crate[0],
            Self::Long(other) => other[0],
            Self::Boxed(named_as_the_crate) => named_as_the_crate[0],
        }
    }
}

fn main() {
    for hash in [Hash::Short([1, 2]), Hash::Long([3, 4, 5, 6]), Hash::Boxed(Box::new([7, 8, 9]))] {
        let sum: u32 = hash.bytes().iter().map(|b| u32::from(*b)).sum();
        println!("{hash:?} {:?} {} {sum}", hash.bytes(), hash.first());
    }
}
