fn main() {
    let small = vec![1.5f32, -0.0, f32::INFINITY, 1e-40];
    let little: Vec<u8> = small.clone().into_iter().flat_map(f32::to_le_bytes).collect();
    let big: Vec<u8> = small.into_iter().flat_map(f32::to_be_bytes).collect();
    let wide: Vec<u8> = vec![-2.25f64, f64::MAX].into_iter().flat_map(f64::to_le_bytes).collect();
    println!("{little:?}");
    println!("{big:?}");
    println!("{wide:?}");
}
