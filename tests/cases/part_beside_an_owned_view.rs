// A function that owns a wrapper around lent bytes and answers a part of another list, by a call that is given
// both, as aws-lc-rs opens a message in place beside its associated data.
struct Aad<A: AsRef<[u8]>>(A);

impl<A: AsRef<[u8]>> AsRef<[u8]> for Aad<A> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

struct Key {
    prefix: usize,
}

struct LessSafeKey {
    key: Key,
}

impl Key {
    fn open_within<'a>(&self, aad: &[u8], in_out: &'a mut [u8], from: usize) -> Result<&'a mut [u8], usize> {
        if aad.is_empty() { return Err(in_out.len()) }
        for (k, b) in in_out[from..].iter_mut().enumerate() { *b ^= aad[k % aad.len()] }
        Ok(&mut in_out[from + self.prefix..])
    }
}

impl LessSafeKey {
    fn open_within<'a, A: AsRef<[u8]>>(&self, aad: Aad<A>, in_out: &'a mut [u8], from: usize) -> Result<&'a mut [u8], usize> {
        self.key.open_within(aad.as_ref(), in_out, from)
    }
}

fn main() {
    let key = LessSafeKey { key: Key { prefix: 1 } };
    let mut message = [1u8, 2, 3, 4, 5, 6];
    let given = vec![1u8, 128];
    if let Ok(part) = key.open_within(Aad(&given[..]), &mut message, 1) {
        println!("{part:?}");
        part[0] = 0;
    }
    println!("{message:?}");
    println!("{:?}", key.open_within(Aad([7u8; 3]), &mut message, 0));
    println!("{:?}", key.open_within(Aad(&given[2..]), &mut message, 0));
}
