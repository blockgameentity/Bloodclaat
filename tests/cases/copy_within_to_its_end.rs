// copy_within over a range that ends at the list's own length, as png's shift_buffer_left: the
// length is read while the list is lent to be written.
struct Buffer {
    data: Vec<u8>,
}

impl Buffer {
    fn shift(&mut self, n: usize) {
        self.data.copy_within(n.., 0);
    }
}

fn main() {
    let mut b = Buffer { data: vec![1, 2, 3, 4, 5] };
    b.shift(2);
    println!("{:?}", b.data);
}
