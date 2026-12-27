fn swap(buf: &mut [u8]) {
    buf.as_chunks_mut::<2>().0.iter_mut().for_each(|c| {
        *c = u16::from_be_bytes(*c).to_ne_bytes();
    });
}

fn turn(buf: &mut [u32]) -> u32 {
    let mut all = 0;
    for four in buf.as_chunks_mut::<4>().0 {
        let was = *four;
        four[0] = was[3];
        four[3] = was[0];
        all += was.iter().sum::<u32>();
    }
    all
}

pub fn run() -> String {
    let mut a = [1u8, 2, 3, 4, 5];
    swap(&mut a);
    let mut b: Vec<u32> = (0..9).collect();
    let all = turn(&mut b);
    format!("{:?} {:?} {}", a, b, all)
}
