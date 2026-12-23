use base::{filled, total, FieldName, Flag, Grid, Ring};

const WIDTH: usize = 4;
pub const GREETING: FieldName<5> = FieldName::new("hello");

pub struct Holder {
    pub name: FieldName<4>,
    pub ring: Ring<u32, 3>,
}

fn doubled<const K: usize>(v: [u32; K]) -> u32 {
    total(v) * 2
}

pub fn run() -> String {
    const NAME: FieldName<{ FieldName::len("message") }> = FieldName::new("message");
    let mut h = Holder { name: FieldName::new("name"), ring: Ring::new(7) };
    h.ring.push(1);
    h.ring.push(2);
    h.ring.push(3);
    h.ring.push(9);
    let bytes: [u8; 6] = filled(2);
    let more = filled::<WIDTH>(3);
    let mut out = format!("{:?} {:?} {}\n", GREETING, NAME, NAME.size());
    out += &format!("{} {:?} {}\n", h.name.as_str(), h.name, h.ring.first());
    out += &format!("{} {} {}\n", doubled([1, 2]), doubled([0; 7]), base::own());
    out += &format!("{:?} {:?}\n", bytes, more);
    let mut grid: Grid<3, 2> = Grid::new();
    grid.cells[1][2] = 8;
    let copy = grid;
    let other = Grid::<2, 2>::new();
    out += &format!("{:?} {} {}\n", grid, copy == grid, other.area());
    out += &format!("{:?} {}\n", grid.row::<1>(), other.twice());
    out += &format!("{} {} {}\n", Flag::<true>.word(), Flag::<false>.word(), FieldName::len("four"));
    out
}
