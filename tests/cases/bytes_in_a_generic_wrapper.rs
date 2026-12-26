// A Copy wrapper over any bytes, as ring's Aad, given on over `&[u8]`, read in pieces and used again.
#[derive(Clone, Copy)]
struct Aad<A>(A);

impl<A: AsRef<[u8]>> Aad<A> {
    fn from(of: A) -> Self {
        Aad(of)
    }
}

impl<A: AsRef<[u8]>> AsRef<[u8]> for Aad<A> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

struct TooLong(usize);

const BLOCK: usize = 4;

fn begin(key: &u8, aad: Aad<&[u8]>, input: &[u8]) -> Result<(usize, [u8; 2]), TooLong> {
    if aad.0.len() + input.len() > 20 {
        return Err(TooLong(aad.0.len() + input.len()));
    }
    Ok((aad.as_ref().len(), [*key, input.len() as u8]))
}

fn seal(key: u8, aad: Aad<&[u8]>, in_out: &mut [u8]) -> Result<usize, TooLong> {
    let (n, [a, b]) = begin(&key, aad, in_out)?;
    for x in in_out.iter_mut() {
        *x ^= a;
    }
    Ok(n + b as usize + aad.as_ref().len())
}

fn sum(aad: Aad<&[u8]>) -> [u8; BLOCK] {
    let mut out = [0u8; BLOCK];
    for part in aad.0.chunks(BLOCK) {
        let mut block = [0u8; BLOCK];
        for (to, from) in block.iter_mut().zip(part) {
            *to = *from;
        }
        for i in 0..BLOCK {
            out[i] ^= block[i];
        }
    }
    out
}

fn main() {
    let mut data = vec![1u8, 2, 3];
    let text = String::from("header");
    let aad = Aad::from(text.as_str());
    let lent = Aad::from(aad.as_ref());
    println!("{:?} {data:?}", seal(7, lent, &mut data).ok());
    println!("{data:?} {:?}", sum(lent));
    let long = [0u8; 18];
    if let Err(TooLong(n)) = seal(7, Aad::from(&long[..]), &mut data) {
        println!("too long: {n}");
    }
}
