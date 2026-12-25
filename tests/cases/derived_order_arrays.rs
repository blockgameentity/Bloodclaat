// A derived order over arrays of any length and element, also inside an `Option`, a tuple or an array.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Range {
    start: u8,
    end: u8,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Sequence {
    One(Range),
    Two([Range; 2]),
    Three([Range; 3]),
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct View {
    words: Option<[u32; 16]>,
    pair: (u8, [u16; 5]),
    grid: [[u8; 3]; 2],
}

pub fn run() -> String {
    let r = |start, end| Range { start, end };
    let mut all = vec![
        Sequence::Three([r(1, 2), r(3, 4), r(5, 6)]),
        Sequence::Two([r(1, 2), r(3, 5)]),
        Sequence::One(r(9, 9)),
        Sequence::Two([r(1, 2), r(3, 4)]),
        Sequence::Three([r(1, 2), r(3, 4), r(5, 5)]),
    ];
    all.sort();
    let mut words = [0u32; 16];
    words[15] = 1;
    let view = |words, last: u16, cell: u8| View { words, pair: (1, [0, 0, 0, 0, last]), grid: [[0, 0, 0], [0, 0, cell]] };
    let mut views = vec![view(Some(words), 0, 0), view(Some([0; 16]), 2, 0), view(None, 1, 1), view(None, 1, 0), view(Some([0; 16]), 1, 0)];
    views.sort();
    format!("{all:?}\n{views:?}\n{:?}\n", views[0].cmp(&views[1]))
}
