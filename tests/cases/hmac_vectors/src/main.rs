//! HMAC-SHA-256 of the RFC 4231 vectors, by hmac 0.13 as aws-sigv4 signs and by 0.12 as sqlx logs in: keys shorter and
//! longer than the block, data in one piece and in two, and `verify` of a right, a wrong and a short code.
//@ gaps-in: block-buffer cmov const-oid ctutils digest hmac sha2

struct Vector {
    key: Vec<u8>,
    data: Vec<u8>,
    code: &'static str,
}

fn vectors() -> Vec<Vector> {
    let of = |key: &[u8], data: &[u8], code| Vector { key: key.to_vec(), data: data.to_vec(), code };
    let counted: Vec<u8> = (1..=25).collect();
    vec![
        of(&[0x0b; 20], b"Hi There", "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"),
        of(b"Jefe", b"what do ya want for nothing?", "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"),
        of(&[0xaa; 20], &[0xdd; 50], "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe"),
        of(&counted, &[0xcd; 50], "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b"),
        of(&[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First", "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"),
        of(
            &[0xaa; 131],
            b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.",
            "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
        ),
    ]
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

mod now {
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::Sha256;

    pub fn sign(key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any length");
        for part in parts {
            mac.update(part);
        }
        mac.finalize().into_bytes().to_vec()
    }

    pub fn verify(key: &[u8], data: &[u8], code: &[u8]) -> bool {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any length");
        mac.update(data);
        mac.verify_slice(code).is_ok()
    }
}

mod before {
    use hmac_before::{Hmac, Mac};
    use sha2_before::Sha256;

    pub fn sign(key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any length");
        for part in parts {
            mac.update(part);
        }
        mac.finalize().into_bytes().to_vec()
    }

    pub fn verify(key: &[u8], data: &[u8], code: &[u8]) -> bool {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any length");
        mac.update(data);
        mac.verify_slice(code).is_ok()
    }
}

fn main() {
    for (n, v) in vectors().iter().enumerate() {
        let (first, rest) = v.data.split_at(v.data.len() / 3);
        for (name, code, in_two, sign_ok) in [
            ("0.13", now::sign(&v.key, &[&v.data]), now::sign(&v.key, &[first, rest]), now::verify as fn(&[u8], &[u8], &[u8]) -> bool),
            ("0.12", before::sign(&v.key, &[&v.data]), before::sign(&v.key, &[first, rest]), before::verify),
        ] {
            assert_eq!(hex(&code), v.code, "vector {n} by {name}");
            assert_eq!(code, in_two);
            let mut wrong = code.clone();
            wrong[31] ^= 1;
            println!("{n} {name} {} {} {} {}", hex(&code), sign_ok(&v.key, &v.data, &code), sign_ok(&v.key, &v.data, &wrong), sign_ok(&v.key, &v.data, &code[..31]));
        }
    }
}
