fn put(mut dst: &mut [u8], src: &[u8]) -> usize {
    let mut done = 0;
    for chunk in src.chunks(2) {
        dst[..chunk.len()].copy_from_slice(chunk);
        dst = &mut dst[chunk.len()..];
        done += chunk.len();
    }
    dst[0] = 99;
    dst[1] += dst.len() as u8;
    fill(dst);
    for x in dst.iter_mut() {
        *x += 1;
    }
    done
}

fn fill(s: &mut [u8]) {
    let n = s.len();
    s[n - 1] = 7;
}

fn cut(mut dst: &mut [u8], keep: usize) {
    dst = &mut dst[1..];
    dst = &mut dst[..keep];
    dst.fill(5);
    let n = dst.len();
    dst[n - 1] = 6;
    let head = &mut dst[..2];
    head[0] = 4;
}

fn main() {
    let mut a = [0u8; 12];
    let n = put(&mut a, &[1, 2, 3, 4, 5]);
    println!("{n} {:?}", a);
    let mut b = [0u8; 8];
    cut(&mut b, 4);
    println!("{:?}", b);
}
