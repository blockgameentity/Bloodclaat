//@ gap: Encoded.lent: expression: RawBorrow
// The derived order of a struct that is all of a list, as const-oid's reference type: Blood derives
// none for a list. What makes one of a list is the gap, the order has to check.
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct Encoded {
    bytes: [u8],
}

impl Encoded {
    pub fn lent(bytes: &[u8]) -> &Encoded {
        unsafe { &*(bytes as *const [u8] as *const Encoded) }
    }
}

fn first<'a>(a: &'a Encoded, b: &'a Encoded) -> &'a Encoded {
    if a.cmp(b) == std::cmp::Ordering::Greater { b } else { a }
}

pub fn run() -> String {
    let (long, short) = (Encoded::lent(&[1, 2, 0]), Encoded::lent(&[1, 2]));
    format!("{:?} {}", first(long, short), long > short)
}
