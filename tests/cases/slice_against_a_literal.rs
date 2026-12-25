// A slice compared with an array literal, as png's entropy skips runs of zeros: the slice gives the
// literal's numbers no type in Blood.
fn zero_runs(buf: &[u8]) -> u64 {
    let mut runs = 0;
    for chunk in buf.chunks_exact(4) {
        if chunk == [0; 4] {
            runs += 1;
        }
    }
    runs
}

fn marked(lengths: &[u8]) -> bool {
    lengths != [1, 2, 3]
}

fn main() {
    let buf = [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
    println!("{} {} {}", zero_runs(&buf), marked(&[1, 2, 3]), marked(&buf));
}
