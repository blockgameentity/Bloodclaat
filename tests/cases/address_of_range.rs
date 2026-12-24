// The address of a range of a list, read by the call it is given to and no further.
unsafe extern "C" {
    fn memcpy(to: *mut u8, from: *const u8, count: usize) -> *mut u8;
}

struct Stream {
    buffered: Vec<u8>,
}

fn drain(stream: &Stream, bytes: &[u8], to: &mut [u8]) {
    let mut done = 0;
    while done < bytes.len() {
        unsafe { memcpy(to.as_mut_ptr().add(done), bytes[done..].as_ptr(), 2.min(bytes.len() - done)) };
        done += 2;
    }
    unsafe { memcpy(to.as_mut_ptr().add(4), stream.buffered[1..].as_ptr(), 2) };
}

fn main() {
    let stream = Stream { buffered: vec![9, 8, 7] };
    let mut to = vec![0u8; 6];
    drain(&stream, &[1, 2, 3, 4], &mut to);
    let own = vec![5u8, 6, 7];
    unsafe { memcpy(to.as_mut_ptr(), own[1..].as_ptr(), 1) };
    println!("{to:?}");
}
