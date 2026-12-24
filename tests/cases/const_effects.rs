const fn patch(mut size: [u8; 16], at: usize, bytes: &[u8; 4]) -> [u8; 16] {
    let p = bytes.as_ptr();
    let mut i = 0;
    while i < 4 {
        size[at + i] = unsafe { *p.add(i) };
        i += 1;
    }
    size
}

struct Lock {
    size: [u8; 16],
}

const fn lock(kind: i32) -> Lock {
    let size = [0; 16];
    let bytes = kind.to_le_bytes();
    let size = patch(size, 4, &bytes);
    Lock { size }
}

const PLAIN: Lock = lock(0);
const RECURSIVE: Lock = lock(0x01020304);

fn sum(l: &Lock) -> u64 {
    l.size.iter().map(|&b| b as u64).sum()
}

pub fn run() -> String {
    format!("{} {} {}\n", sum(&PLAIN), sum(&RECURSIVE), RECURSIVE.size[4])
}
