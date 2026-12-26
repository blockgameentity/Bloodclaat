// A default method without a receiver, called by the name of a generic type that nothing else says.
use std::marker::PhantomData;

trait Format {
    const WIDTH: usize;
}

struct Short;
struct Long;

impl Format for Short {
    const WIDTH: usize = 1;
}

impl Format for Long {
    const WIDTH: usize = 2;
}

trait Checked: Sized {
    fn validate(bytes: &[u8]) -> Result<(), String>;
    fn make(bytes: &[u8]) -> Self;
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::validate(bytes)?;
        Ok(Self::make(bytes))
    }
}

struct Fields<const LEN: usize, F: Format> {
    data: Vec<u8>,
    of: PhantomData<F>,
}

impl<const LEN: usize, F: Format> Checked for Fields<LEN, F> {
    fn validate(bytes: &[u8]) -> Result<(), String> {
        if bytes.len() < LEN * F::WIDTH {
            return Err(format!("{} bytes for {} of {}", bytes.len(), LEN, F::WIDTH));
        }
        Ok(())
    }
    fn make(bytes: &[u8]) -> Self {
        Fields { data: bytes[..LEN * F::WIDTH].to_vec(), of: PhantomData }
    }
}

struct Pair<F: Format> {
    fields: Fields<2, F>,
}

impl<F: Format> Pair<F> {
    fn check(bytes: &[u8]) -> Result<usize, String> {
        let fields = <Fields<2, F> as Checked>::parse(bytes)?;
        Ok(fields.data.len())
    }
    fn read(bytes: &[u8]) -> Result<Pair<F>, String> {
        Ok(Pair { fields: Checked::parse(bytes)? })
    }
}

fn main() {
    println!("{:?} {:?}", Pair::<Short>::check(&[1, 2, 3]), Pair::<Long>::check(&[1, 2, 3]));
    println!("{:?}", Pair::<Long>::read(&[1, 2, 3, 4, 5]).map(|p| p.fields.data));
}
