//! Words read from bytes in pieces of a size only the type says, as rand_core's `read_words`.
pub trait Word: Copy + Default {
    type Bytes: Default + AsMut<[u8]> + AsRef<[u8]>;
    fn from_le_bytes(bytes: Self::Bytes) -> Self;
    fn to_le_bytes(self) -> Self::Bytes;
}

impl Word for u64 {
    type Bytes = [u8; 8];
    fn from_le_bytes(bytes: [u8; 8]) -> u64 {
        u64::from_le_bytes(bytes)
    }
    fn to_le_bytes(self) -> [u8; 8] {
        u64::to_le_bytes(self)
    }
}

impl Word for u32 {
    type Bytes = [u8; 4];
    fn from_le_bytes(bytes: [u8; 4]) -> u32 {
        u32::from_le_bytes(bytes)
    }
    fn to_le_bytes(self) -> [u8; 4] {
        u32::to_le_bytes(self)
    }
}

pub fn read_words<W: Word, const N: usize>(src: &[u8]) -> [W; N] {
    assert_eq!(size_of_val(src), size_of::<[W; N]>());
    let mut dst = [W::default(); N];
    let chunks = src.chunks_exact(size_of::<W>());
    for (out, chunk) in dst.iter_mut().zip(chunks) {
        let mut buf: W::Bytes = Default::default();
        buf.as_mut().copy_from_slice(chunk);
        *out = W::from_le_bytes(buf);
    }
    dst
}

pub fn fill_bytes<E, W: Word>(dst: &mut [u8], mut next_word: impl FnMut() -> Result<W, E>) -> Result<(), E> {
    let mut chunks = dst.chunks_exact_mut(size_of::<W>());
    for chunk in &mut chunks {
        let val = next_word()?;
        chunk.copy_from_slice(val.to_le_bytes().as_ref());
    }
    let rem = chunks.into_remainder();
    if !rem.is_empty() {
        let val = next_word()?.to_le_bytes();
        rem.copy_from_slice(&val.as_ref()[..rem.len()]);
    }
    Ok(())
}

pub fn run() -> String {
    let bytes: Vec<u8> = (1..=32).collect();
    let wide: [u64; 4] = read_words(&bytes);
    let short: [u32; 2] = read_words(&bytes[..8]);
    let mut at = 0x0102_0304_0506_0708u64;
    let mut out = [0u8; 11];
    let done: Result<(), String> = fill_bytes(&mut out, || {
        at = at.rotate_left(8);
        Ok(at)
    });
    let mut four = [0u8; 6];
    let failed: Result<(), &str> = fill_bytes(&mut four, || Err::<u32, _>("no word"));
    format!("{wide:x?} {short:x?} {done:?} {out:?} {failed:?} {four:?}")
}
