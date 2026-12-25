// Functions of std handed on by name.
fn main() {
    let size: Option<f32> = Some(-2.5);
    println!("{:?}", size.map(f32::abs));
    println!("{:?}", size.map(f32::to_bits));
    let times = vec![1.5f64, 2.0, 1e21];
    let at: Vec<String> = times.iter().map(f64::to_string).collect();
    println!("{at:?}");
    let arms: Vec<Vec<u32>> = vec![vec![1], vec![]];
    println!("{}", arms.iter().any(Vec::is_empty));
}
