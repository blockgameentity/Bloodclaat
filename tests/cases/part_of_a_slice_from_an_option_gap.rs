// A struct with a `&mut [u8]` of its own is changed through the `Option` that lends it: Blood changes nothing inside a pattern, and gives no writable slice back that was taken out.
//@ gap: a struct that keeps a `&mut [u8]`, changed where an `Option` lends it
struct Window<'a> {
    buffer: &'a mut [u8],
    filled: usize,
}

impl Window<'_> {
    fn take(&mut self, byte: u8) {
        self.buffer[self.filled] = byte;
        self.filled += 1;
    }
}

fn next(byte: u8, window: Option<&mut Window<'_>>) -> usize {
    match window {
        Some(window) => {
            window.take(byte);
            window.filled
        }
        None => 0,
    }
}

fn main() {
    let mut buffer = [9; 4];
    let mut window = Window { buffer: &mut buffer, filled: 1 };
    println!("{} {} {}", next(5, Some(&mut window)), next(6, Some(&mut window)), next(7, None));
    println!("{buffer:?}");
}
