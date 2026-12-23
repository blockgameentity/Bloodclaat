//! An enum without `Default` assigned after its declaration, and an a derived `Default` over a slice.
#[derive(Clone, Copy)]
enum Mode {
    Head(u8),
    Done,
    Flags,
}

fn pick(x: u32) -> Mode {
    let mode;
    if x > 2 {
        mode = Mode::Flags;
    } else if x > 0 {
        mode = Mode::Head(x as u8);
    } else {
        mode = Mode::Done;
    }
    mode
}

fn name(m: Mode) -> u32 {
    match m {
        Mode::Head(n) => n as u32,
        Mode::Done => 10,
        Mode::Flags => 20,
    }
}

pub fn run() -> String {
    let n = later(0) + later(1);
    format!("{} {} {} {n}\n", name(pick(0)), name(pick(1)), name(pick(3)))
}

#[derive(Default)]
pub struct Bytes<'a>(&'a [u8]);

pub fn later(n: u32) -> u32 {
    let mode: Mode;
    let extra;
    match n {
        0 => {
            mode = Mode::Flags;
            extra = Mode::Done;
        }
        _ => {
            mode = Mode::Head(2);
            extra = Mode::Flags;
        }
    }
    name(mode) * 100 + name(extra) + Bytes::default().0.len() as u32
}
