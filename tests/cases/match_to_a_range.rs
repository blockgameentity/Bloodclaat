// A match over constants of a struct that answers a range, with guards, unreachable!() and returning
// arms among them, as png's start_chunk picks the length a chunk may have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Kind(pub [u8; 2]);

const HEAD: Kind = Kind(*b"hd");
const DATA: Kind = Kind(*b"dt");
const TEXT: Kind = Kind(*b"tx");
const END: Kind = Kind(*b"nd");

fn critical(k: Kind) -> bool {
    k.0[0] == b'Z'
}

fn start(k: Kind, length: u32, text: bool) -> Result<bool, u32> {
    let target = match k {
        HEAD => 13..=13,
        END => 0..=0,
        TEXT if text => 0..=u32::MAX >> 1,
        DATA => unreachable!(),
        _ if critical(k) => {
            return Err(1);
        }
        _ => {
            return Ok(false);
        }
    };
    Ok(target.contains(&length))
}

fn main() {
    for k in [HEAD, END, TEXT, Kind(*b"Zz"), Kind(*b"aa")] {
        println!("{:?} {:?}", start(k, 13, true), start(k, 0, false));
    }
}
