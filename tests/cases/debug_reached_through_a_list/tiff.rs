use half::f16;

#[derive(Debug)]
pub enum Decoded {
    U8(Vec<u8>),
    F16(Vec<f16>),
}

pub fn decode(bits: &[u16]) -> Decoded {
    if bits.is_empty() { Decoded::U8(vec![1]) } else { Decoded::F16(bits.iter().map(|&b| f16::from_bits(b)).collect()) }
}
