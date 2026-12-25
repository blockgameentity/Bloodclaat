// Closures bound two at once by a tuple.
struct Image { width: u32, height: u32 }

fn mips(d: &Image, block: u32) -> Vec<(u32, u32)> {
    let dim = |base: u32, i: u32| (base >> i).max(1);
    let (width, height) = (|i| dim(d.width, i), |i| dim(d.height, i));
    let padded = |i| (width(i).next_multiple_of(block), height(i).next_multiple_of(block));
    (0..4).map(padded).chain([(width(0), height(1))]).collect()
}

fn main() {
    println!("{:?}", mips(&Image { width: 37, height: 16 }, 4));
}
