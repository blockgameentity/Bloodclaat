// A default method of a trait that hands its owned `self` to a generic one, on a struct that holds
// a `&mut`, as serde's `newtype_variant` of serde_json's `UnitVariantAccess`.
// The call of the default method is still a gap; what is written of it has to pass `blood check`.
//@ gap: a struct that holds a `&mut` and is passed on

struct Reader {
    at: u32,
}

trait Variant: Sized {
    fn seed<T: Into<u64>>(self, seed: T) -> u64;

    fn plain(self) -> u64 {
        self.seed(7u8)
    }
}

struct Access<'a> {
    reader: &'a mut Reader,
}

impl<'a> Variant for Access<'a> {
    fn seed<T: Into<u64>>(self, seed: T) -> u64 {
        self.reader.at += 1;
        seed.into() * 10 + u64::from(self.reader.at)
    }
}

fn main() {
    let mut reader = Reader { at: 0 };
    let access = Access { reader: &mut reader };
    let made = access.plain();
    println!("{made} {}", reader.at);
}
