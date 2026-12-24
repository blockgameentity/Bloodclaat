//! A list that is given away after C, or a function that keeps nothing, has filled it through its
//! address: it is named after the call, and lists made in between do not take its place.

fn junk() -> u64 {
    let mut all = Vec::new();
    for i in 0..16u8 {
        all.push(vec![200 + i; 64]);
    }
    all.iter().map(|v| u64::from(v[0])).sum()
}


fn set(to: *mut u8, byte: u8, len: usize) -> bool {
    for i in 0..len {
        unsafe { *to.add(i) = byte };
    }
    true
}

fn filled(byte: u8) -> Vec<u8> {
    let mut bytes = vec![0u8; 64];
    set(bytes.as_mut_ptr(), byte, 64);
    bytes
}

fn refused(give: bool) -> Option<Vec<u8>> {
    let mut bytes = vec![0u8; 64];
    let done = set(unsafe { bytes.as_mut_ptr().add(1) }, 9, 63);
    let j = junk();
    if !give {
        return None;
    }
    println!("{done} {j}");
    Some(bytes)
}

fn main() {
    let a = filled(5);
    let b = filled(6);
    let j = junk();
    println!("{} {} {j}", a[63], b[0]);
    let twice = |n: u8| {
        let mut own = vec![n; 64];
        set(own.as_mut_ptr(), n + 1, 1);
        own
    };
    let c = twice(40);
    println!("{} {}", c[0], c[1]);
    println!("{:?}", refused(true).map(|v| (v[0], v[1])));
    println!("{}", refused(false).is_none());
    println!("{:?}", listed(&[4, 5, 6]));
}

// A function that answers a list keeps no pointer to what it was lent.
fn set_from(to: *mut u8, from: *const u8, len: usize) {
    unsafe { std::ptr::copy_nonoverlapping(from, to, len) };
}

fn listed(src: &[u8]) -> Vec<u8> {
    let mut out = [0u8; 3];
    set_from(out.as_mut_ptr(), src.as_ptr(), 3);
    out.to_vec()
}
