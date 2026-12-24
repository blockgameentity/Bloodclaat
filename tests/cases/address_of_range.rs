// The address of a range of a list, read by the call it is given to and no further, in a function
// that keeps a pointer elsewhere.
unsafe extern "C" {
    fn memcmp(a: *const u8, b: *const u8, count: usize) -> i32;
}

struct Stream {
    buffered: Vec<u8>,
    last: *const u8,
}

fn drain(stream: &mut Stream, bytes: &[u8]) -> u32 {
    stream.last = std::ptr::null();
    let mut same = 0;
    let mut done = 0;
    while done < bytes.len() {
        same += (unsafe { memcmp(bytes[done..].as_ptr(), bytes.as_ptr(), 1) } == 0) as u32;
        done += 1;
    }
    same + (unsafe { memcmp(stream.buffered[1..].as_ptr(), bytes[2..].as_ptr(), 2) } == 0) as u32
}

fn main() {
    let mut stream = Stream { buffered: vec![9, 3, 4], last: std::ptr::null() };
    let same = drain(&mut stream, &[1, 2, 3, 4]);
    println!("{same} {}", stream.last.is_null());
}
