//! Forms that type-checked in Rust and need care in Blood: constants behind references, lists
//! returned per branch, repeat arrays in constants, and branches that only panic.
pub struct Mask {
    pub words: [u32; 2],
}

pub const LOW: &Mask = &Mask { words: [1, 2] };
const ZEROS: &[u8] = &[0; 5];

#[derive(Clone, Copy)]
pub enum Icon {
    Arrow,
    Wait,
    None,
}

impl Icon {
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Icon::Arrow => &["left", "arrow"],
            Icon::Wait => &["watch"],
            Icon::None => &[],
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Small,
    Large,
}

fn kind(n: u32) -> Kind {
    let chosen = if n < 10 {
        Kind::Small
    } else if n < 100 {
        Kind::Large
    } else {
        unreachable!()
    };
    let same = match chosen {
        Kind::Small => Kind::Small,
        Kind::Large if n > 1000 => panic!("too large"),
        Kind::Large => Kind::Large,
    };
    same
}

fn sum(mask: &Mask) -> u32 {
    mask.words[0] + mask.words[1]
}

pub fn run() -> String {
    let mut out = format!("{} {}\n", sum(LOW), ZEROS.len());
    for icon in [Icon::Arrow, Icon::Wait, Icon::None] {
        for name in icon.names() {
            out.push_str(name);
        }
        out.push_str(&format!(" {}\n", icon.names().len()));
    }
    out.push_str(if kind(5) == Kind::Small && kind(50) == Kind::Large { "kinds\n" } else { "wrong\n" });
    out
}
