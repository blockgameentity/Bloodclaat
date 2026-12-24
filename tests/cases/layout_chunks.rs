use std::alloc::Layout;

fn layouts(size: usize, align: usize) -> String {
    match Layout::from_size_align(size, align) {
        Ok(l) => format!("{}/{}", l.size(), l.align()),
        Err(e) => format!("{e} {e:?}"),
    }
}

fn sums(data: &[u8], size: usize) -> (u32, usize) {
    let mut it = data.chunks_exact(size);
    let mut total = 0u32;
    for chunk in it.by_ref() {
        total = total * 10 + chunk.iter().map(|&b| b as u32).sum::<u32>();
    }
    (total, it.remainder().len())
}

fn main() {
    println!("{}", layouts(24, 8));
    println!("{}", layouts(0, 1));
    println!("{}", layouts(8, 3));
    println!("{}", layouts(8, 0));
    println!("{}", layouts(isize::MAX as usize, 2));
    println!("{}", layouts(isize::MAX as usize, 1));
    let a = Layout::array::<u64>(5).unwrap();
    println!("{}/{}", a.size(), a.align());
    println!("{}", Layout::array::<u32>(usize::MAX / 2).is_err());
    println!("{:?}", sums(&[1, 2, 3, 4, 5, 6, 7], 3));
    println!("{:?}", sums(&[9, 9], 5));
}
