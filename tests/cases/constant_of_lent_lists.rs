// Constants of a struct that lends lists, and a function that makes one of lists it was lent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group<'a> {
    pub p: &'a [u8],
    pub g: &'a [u8],
}

impl Group<'static> {
    pub fn named(n: u32) -> Option<Self> {
        match n {
            2 => Some(SMALL),
            3 => Some(LARGE),
            _ => None,
        }
    }
}

impl<'a> Group<'a> {
    pub fn trimmed(p: &'a [u8], g: &'a [u8]) -> Self {
        fn trim(buf: &[u8]) -> &[u8] {
            for start in 0..buf.len() {
                if buf[start] != 0 {
                    return &buf[start..];
                }
            }
            &[]
        }
        Group { p: trim(p), g: trim(g) }
    }
    pub fn number(&self) -> Option<u32> {
        match *self {
            SMALL => Some(2),
            LARGE => Some(3),
            _ => None,
        }
    }
}

pub const SMALL: Group<'static> = Group { p: &[0xff, 0xfe, 3], g: &[2] };
pub const LARGE: Group<'static> = Group { p: &[0xff, 0xff, 0xff, 0xff, 9], g: &[2] };

fn main() {
    let read = vec![0, 0, 0xff, 0xfe, 3];
    let own = Group::trimmed(&read, &[0, 2]);
    println!("{own:?} {:?}", own.number());
    println!("{:?} {:?}", Group::named(3), Group::named(4));
    println!("{} {}", own == SMALL, own == LARGE);
    println!("{}", LARGE.p.len() + SMALL.g.len());
}
