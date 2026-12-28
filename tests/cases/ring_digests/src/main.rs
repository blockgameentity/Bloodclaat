//! ring's SHA-256, SHA-384 and SHA-512, whole and in pieces, against the examples published with FIPS 180-4. The hashing is
//! ring's own, in assembler where the processor has the instructions for it.
//@ gaps-in: ring untrusted
use ring::digest::{self, Algorithm, Context, SHA256, SHA384, SHA512};

fn hex(of: &[u8]) -> String {
    of.iter().map(|b| format!("{b:02x}")).collect()
}

/// The digest of `times` times `a`, given in pieces of uneven length.
fn many(algorithm: &'static Algorithm, times: usize) -> digest::Digest {
    let piece = [b'a'; 306];
    let mut context = Context::new(algorithm);
    let (mut left, mut len) = (times, 1);
    while left > 0 {
        let now = len.min(left);
        context.update(&piece[..now]);
        left -= now;
        len = len % 300 + 7;
    }
    context.finish()
}

fn show(name: &str, got: &[u8], published: &str) {
    let got = hex(got);
    println!("{name}: {} {got}", if got == published { "as published" } else { "WRONG" });
}

fn main() {
    show("SHA-256 of nothing", digest::digest(&SHA256, b"").as_ref(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    show("SHA-256 of abc", digest::digest(&SHA256, b"abc").as_ref(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    show("SHA-256 of two blocks", digest::digest(&SHA256, b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").as_ref(), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    show("SHA-256 of a million", many(&SHA256, 1_000_000).as_ref(), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    show("SHA-384 of nothing", digest::digest(&SHA384, b"").as_ref(), "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b");
    show("SHA-384 of abc", digest::digest(&SHA384, b"abc").as_ref(), "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7");
    show("SHA-384 of two blocks", digest::digest(&SHA384, b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu").as_ref(), "09330c33f71147e83d192fc782cd1b4753111b173b3b05d22fa08086e3b0f712fcc7c71a557e2db966c3e9fa91746039");
    show("SHA-384 of a million", many(&SHA384, 1_000_000).as_ref(), "9d0e1809716474cb086e834e310a4a1ced149e9c00f248527972cec5704c2a5b07b8b3dc38ecc4ebae97ddd87f3d8985");
    show("SHA-512 of nothing", digest::digest(&SHA512, b"").as_ref(), "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e");
    show("SHA-512 of abc", digest::digest(&SHA512, b"abc").as_ref(), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    show("SHA-512 of two blocks", digest::digest(&SHA512, b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu").as_ref(), "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909");
    show("SHA-512 of a million", many(&SHA512, 1_000_000).as_ref(), "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b");
}
