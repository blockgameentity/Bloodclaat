#[derive(Clone, Copy)]
struct Chunks<const N: usize> {
    flat: [u32; 8],
}

impl<const N: usize> Chunks<N> {
    fn size(self) -> usize {
        N + self.flat[0] as usize
    }
}

impl From<Chunks<8>> for Chunks<4> {
    fn from(twice: Chunks<8>) -> Self {
        Chunks { flat: twice.flat }
    }
}

fn takes(c: Chunks<4>) -> usize {
    c.size()
}

fn main() {
    let c: Chunks<8> = Chunks { flat: [1; 8] };
    println!("{} {}", c.size(), takes(c.into()));
}
