fn fill(out: &mut [u32], columns: &[u32]) {
    for (out, &column) in out.as_chunks_mut::<2>().0.iter_mut().zip(columns) {
        out[0] = column;
        out[1] += column * 10;
    }
}

fn main() {
    let mut out = [1u32; 7];
    fill(&mut out, &[3, 4, 5, 6]);
    println!("{out:?}");
    for pair in out.as_chunks_mut::<3>().0 {
        pair[2] = pair[0] + pair[1];
    }
    println!("{out:?}");
    for (at, pair) in out[1..].as_chunks_mut::<2>().0.iter_mut().enumerate() {
        pair[0] = at as u32;
    }
    println!("{out:?}");
}
