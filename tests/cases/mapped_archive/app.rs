//! A cache entry written and read with `rkyv`, as the program caches its translated shaders.

use rkyv::util::AlignedVec;
use rkyv::{from_bytes, to_bytes, Archive};

rkyv::archive!(Cached, ArchivedCached {
    spirv: u8,
    inputs: (u32, u8),
    outputs: u32,
    mesh: u32,
    cbvs: u8,
    srvs: u8
});

// What `rkyv` 0.8.18 writes for `sample`.
const SAMPLE: [u8; 80] = [
    1, 2, 3, 0, 4, 3, 2, 1, 5, 0, 0, 0, 6, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0, 0, 9, 10, 11, 12, 13, 14,
    0, 0, 224, 255, 255, 255, 3, 0, 0, 0, 220, 255, 255, 255, 2, 0, 0, 0, 228, 255, 255, 255, 1, 0,
    0, 0, 224, 255, 255, 255, 0, 0, 0, 0, 216, 255, 255, 255, 5, 0, 0, 0, 213, 255, 255, 255, 1, 0,
    0, 0,
];

// And for one with nothing in it.
const EMPTY: [u8; 48] = [
    0, 0, 0, 0, 0, 0, 0, 0, 248, 255, 255, 255, 0, 0, 0, 0, 240, 255, 255, 255, 0, 0, 0, 0, 232,
    255, 255, 255, 0, 0, 0, 0, 224, 255, 255, 255, 0, 0, 0, 0, 216, 255, 255, 255, 0, 0, 0, 0,
];

fn sample() -> Cached {
    Cached {
        spirv: vec![1, 2, 3],
        inputs: vec![(0x01020304, 5), (6, 7)],
        outputs: vec![8],
        mesh: Vec::new(),
        cbvs: vec![9, 10, 11, 12, 13],
        srvs: vec![14],
    }
}

fn encode<T: Archive>(value: &T) -> Result<Vec<u8>, String> {
    let raw = to_bytes::<rkyv::rancor::Error>(value).map_err(|e| format!("serialize: {e}"))?;
    Ok(raw.as_slice().iter().copied().collect())
}

fn decode<T: Archive>(raw: &[u8]) -> Result<T, String> {
    let mut aligned = AlignedVec::<16>::with_capacity(raw.len());
    aligned.extend_from_slice(raw);
    from_bytes::<T, rkyv::rancor::Error>(&aligned).map_err(|e| format!("deserialize: {e}"))
}

fn main() {
    let written = encode(&sample()).unwrap_or_default();
    println!("{written:?}");
    println!("same {}", written == SAMPLE);
    let empty = Cached { spirv: vec![], inputs: vec![], outputs: vec![], mesh: vec![], cbvs: vec![], srvs: vec![] };
    println!("same {}", encode(&empty).unwrap_or_default() == EMPTY);
    match decode::<Cached>(&SAMPLE) {
        Ok(back) => println!("{} {:?}", back == sample(), back),
        Err(error) => println!("{error}"),
    }
    for cut in [0, 20, 47, 79] {
        println!("{cut} {}", decode::<Cached>(&written[..cut]).is_ok());
    }
    let root = written.len() - 48;
    let damages: [(usize, u8); 8] = [(root, 0), (root + 4, 200), (root + 8, 1), (root + 16, 3), (root + 16, 221), (75, 1), (72, 1), (root + 3, 0)];
    for (at, byte) in damages {
        let mut bytes = written.clone();
        bytes[at] = byte;
        match decode::<Cached>(&bytes) {
            Ok(back) => println!("{at} {byte} read {back:?}"),
            Err(error) => println!("{at} {byte} {error}"),
        }
    }
}
