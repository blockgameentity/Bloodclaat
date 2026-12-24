fn scatter<const N: usize>(src: &[u8], dst: &mut [u8], order: &[usize]) {
    let tiled = dst.as_chunks_mut::<N>().0;
    let linear = src.as_chunks::<N>().0;
    for (input, &at) in linear.iter().zip(order) {
        tiled[at] = *input;
    }
}

fn gather<const N: usize>(src: &[u8], dst: &mut [u8], order: &[usize], row: usize) {
    let tiled = src.as_chunks::<N>().0;
    let linear = dst[row..][..order.len() * N].as_chunks_mut::<N>().0;
    for (out, &at) in linear.iter_mut().zip(order) {
        *out = tiled[at];
    }
}

fn split(samples: &[u32], out: &mut [u8]) {
    let (left, right) = out.split_at_mut(samples.len() * 2);
    let (left, _) = left.as_chunks_mut::<4>();
    let (right, _) = right.as_chunks_mut::<4>();
    for (index, pair) in samples.as_chunks::<2>().0.iter().enumerate() {
        left[index] = pair[0].to_le_bytes();
        right[index] = pair[1].to_le_bytes();
    }
}

fn main() {
    let src: Vec<u8> = (0..17).collect();
    let mut dst = vec![0u8; 18];
    scatter::<4>(&src, &mut dst, &[2, 0, 3, 1]);
    println!("{:?}", dst);
    let mut lin = vec![9u8; 20];
    gather::<2>(&src, &mut lin, &[7, 1, 0, 5], 3);
    println!("{:?}", lin);
    let mut out = vec![7u8; 19];
    split(&[1, 0x0203_0405, 6, 7], &mut out);
    println!("{:?}", out);
    lengths();
}

// A copy for a length of 0 holds the branch that never runs.
fn either<const N: usize>(dst: &mut [u8]) {
    if N == 0 {
        dst[0] = 1;
    } else {
        let pieces = dst.as_chunks_mut::<N>().0;
        for piece in pieces.iter_mut() {
            *piece = [2; N];
        }
        let fixed = dst.as_chunks::<N>().0;
        println!("{}", fixed.len());
    }
}

fn lengths() {
    let mut dst = [0u8; 5];
    either::<0>(&mut dst);
    either::<2>(&mut dst);
    println!("{:?}", dst);
}
