// The first key is used where it is made, so nothing here names its type.
use keys::signature::{SUM, Unparsed, Verify};

struct Algorithm {
    verification: &'static dyn Verify,
}

impl Algorithm {
    fn verify_signature(&self, public_key: &[u8], message: &[u8]) -> Result<(), ()> {
        Unparsed::new(self.verification, public_key).verify(message).map_err(|_| ())
    }
}

pub fn run() -> String {
    let list = vec![200u8, 50, 3];
    let by_sum = Algorithm { verification: &SUM };
    let mut out = format!("{:?} {:?}\n", by_sum.verify_signature(&list[1..], &[202]), by_sum.verify_signature(&list, &[1]));
    let owned = Unparsed::new(&SUM, &list);
    out += &format!("{:?} {:?}\n", owned.as_ref(), owned.verify(&[2]).is_ok());
    out += &format!("{:?}\n", keys::encode(&[1, 2]));
    out
}
