//! `IoSlice::new` of a `Cow` whose variant is asked lends the bytes it holds, as x11rb's requests
//! are sent.

use std::borrow::Cow;
use std::io::IoSlice;

fn main() {
    let tail = [3u8, 4, 5];
    let bytes: Vec<Cow<[u8]>> = vec![Cow::Owned(vec![1, 2]), Cow::Borrowed(&tail[..])];
    let slices = [IoSlice::new(&bytes[0]), IoSlice::new(&bytes[1])];
    let owned = matches!(bytes[0], Cow::Owned(_));
    println!("{} {} {} {owned}", slices[0].len(), slices[1].len(), slices[1][0]);
}
