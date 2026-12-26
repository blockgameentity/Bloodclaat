// The rest of a `&mut [u8]` split once more and both parts filled, as ring's pkcs1_encode.
pub fn encode(prefix: &[u8], hash: &[u8], m_out: &mut [u8]) {
    let em = m_out;
    let digest_len = prefix.len() + hash.len();
    assert!(em.len() >= digest_len + 11);
    let pad_len = em.len() - digest_len - 3;
    em[0] = 0;
    em[1] = 1;
    #[allow(clippy::needless_range_loop)]
    for i in 0..pad_len {
        em[2 + i] = 0xff;
    }
    em[2 + pad_len] = 0;
    let (digest_prefix, digest_dst) = em[3 + pad_len..].split_at_mut(prefix.len());
    digest_prefix.copy_from_slice(prefix);
    digest_dst.copy_from_slice(hash);
}

pub fn run() -> String {
    let mut out = vec![9; 20];
    encode(&[1, 2, 3], &[4, 5, 6, 7], &mut out);
    format!("{out:?}")
}
