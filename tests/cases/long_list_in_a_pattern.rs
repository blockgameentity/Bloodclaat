// A constant that holds a long list, matched on, as the groups of rustls' ffdhe_groups: one condition
// for each number nests deeper than Blood reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Group<'a> {
    p: &'a [u8],
    g: &'a [u8],
}

const SMALL: Group<'static> = Group { p: &[255; 300], g: &[2] };
const LARGE: Group<'static> = Group { p: &[254; 400], g: &[2] };
const TABLE: [i16; 20] = [-7, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];

impl<'a> Group<'a> {
    fn name(&self) -> Option<&'static str> {
        match *self {
            SMALL => Some("small"),
            LARGE => Some("large"),
            _ => None,
        }
    }
}

fn is_table(t: &[i16; 20]) -> bool {
    matches!(*t, TABLE)
}

fn main() {
    let small = vec![255u8; 300];
    let mut large = vec![254u8; 400];
    println!("{:?}", Group { p: &small, g: &[2] }.name());
    println!("{:?}", Group { p: &small[1..], g: &[2] }.name());
    println!("{:?}", Group { p: &small, g: &[3] }.name());
    println!("{:?}", Group { p: &large, g: &[2] }.name());
    large[399] = 0;
    println!("{:?}", Group { p: &large, g: &[2] }.name());
    let mut t = TABLE;
    println!("{}", is_table(&t));
    t[0] = 7;
    println!("{}", is_table(&t));
}
