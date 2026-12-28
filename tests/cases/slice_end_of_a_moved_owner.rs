// The end of a slice that is given a name is asked of a value that a call then takes, as aws-lc-rs makes a
// key of the length its `Okm` tells and has that `Okm` fill it.
#[derive(Debug)]
struct Kind {
    key_len: usize,
    name: &'static str,
}

static SHORT: Kind = Kind { key_len: 3, name: "short" };
static LONG: Kind = Kind { key_len: 6, name: "long" };

struct Okm {
    len: &'static Kind,
    seed: Vec<u8>,
}

impl Okm {
    fn len(&self) -> &Kind {
        self.len
    }

    fn fill(self, out: &mut [u8]) -> Result<usize, String> {
        if self.seed.is_empty() { return Err("no seed".to_string()) }
        for (k, o) in out.iter_mut().enumerate() { *o = self.seed[k % self.seed.len()] + k as u8 }
        Ok(out.len())
    }
}

fn key(okm: Okm) -> Result<(String, Vec<u8>), String> {
    let mut bytes = [0u8; 8];
    let bytes = &mut bytes[..okm.len().key_len];
    let name = okm.len().name.to_string();
    let filled = okm.fill(bytes)?;
    bytes[0] += filled as u8;
    Ok((name, bytes.to_vec()))
}

fn main() {
    println!("{:?}", key(Okm { len: &SHORT, seed: vec![10, 20] }));
    println!("{:?}", key(Okm { len: &LONG, seed: vec![1, 2, 3, 4] }));
    println!("{:?}", key(Okm { len: &LONG, seed: vec![] }));
}
