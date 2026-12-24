struct Table {
    slots: Vec<u32>,
    bytes: Vec<u8>,
}

fn patch(image: &mut [u8], to: usize, v: &[u8]) -> bool {
    match image.get_mut(to..to + v.len()) {
        Some(d) => {
            d.copy_from_slice(v);
            true
        }
        None => false,
    }
}

fn put(t: &mut Table, at: usize) -> Option<()> {
    let d = t.bytes.get_mut(at..at + 2)?;
    d.copy_from_slice(&[7, 8]);
    Some(())
}

fn bump(t: &mut Table, handle: usize) -> Option<u32> {
    let slot = t.slots.get_mut((handle - 4) / 2)?;
    *slot += 1;
    Some(*slot)
}



fn main() {
    let mut t = Table { slots: vec![1, 2, 3], bytes: vec![0; 6] };
    println!("{} {}", patch(&mut t.bytes, 1, &[1, 2]), patch(&mut t.bytes, 5, &[1, 2]));
    println!("{:?} {:?}", put(&mut t, 3), put(&mut t, 5));
    println!("{:?} {:?}", bump(&mut t, 6), bump(&mut t, 40));
    println!("{:?} {:?}", t.slots, t.bytes);
}
