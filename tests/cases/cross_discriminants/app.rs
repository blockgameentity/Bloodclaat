use ops::{Low, Op};

const OP_LOAD: u32 = Op::Load as u32;

#[derive(Debug)]
pub enum Error { Low(Low), Short }

#[automatically_derived]
impl std::convert::From<Low> for Error {
    #[allow(deprecated)]
    fn from(source: Low) -> Self { Error::Low(source) }
}

fn low(x: u32) -> Result<u32, Low> { if x > 3 { Ok(x) } else { Err(Low { at: x }) } }
fn high(x: u32) -> Result<u32, Error> { Ok(low(x)? + 1) }

fn key(x: u32) -> u32 {
    match x {
        v if v == Op::Store as u32 => 2,
        OP_LOAD => 1,
        _ => 0,
    }
}

struct Pool { info: Vec<Option<(u16, u8)>>, seen: Vec<bool> }
fn pool(n: usize, ops: &[u32]) -> Pool {
    let mut pool = Pool { info: vec![None; n], seen: vec![false; n] };
    for op in ops.chunks(2) {
        pool.info[op[0] as usize] = Some((op[1] as u16, 1));
        pool.seen[op[0] as usize] = true;
    }
    pool
}

fn word(bytes: &[u8], i: usize) -> u32 { u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) }

fn sizes(v: &[u8], w: Vec<u32>) -> String {
    let a: Result<[u8; 2], _> = <[u8; 2]>::try_from(v);
    let b = <[u32; 2]>::try_from(w);
    let e = a.map_err(|e| format!("{e}; {e:?}"));
    let b = match b { Ok(a) => a[0] + a[1], Err(v) => v[0] + 100 };
    format!("{e:?} {b}")
}

fn both(a: Option<u32>, b: &[u32], c: Option<u32>) -> Vec<u32> {
    a.iter().chain(b.iter()).chain(c.iter()).copied().collect()
}

pub fn run() -> String {
    let p = pool(4, &[1, 32, 3, 64]);
    let lengths = sizes(&[1, 2], vec![3, 4]) + &sizes(&[1], vec![5]);
    format!(
        "{lengths} {:?} {:?} {} {} {} {:?} {:?} {} {:?} {:?}",
        high(2), high(9), key(62), key(61), Op::Nop as u32 + OP_LOAD, p.info, p.seen,
        word(&[1, 2, 3, 4, 5], 1), both(Some(1), &[2, 3], Some(4)), both(None, &[], None),
    )
}
