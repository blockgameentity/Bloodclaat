// The last pair of a list taken apart where it stands, before the list grows; and floats written with an `E`.
struct Big {
    data: Vec<u64>,
}

fn grow(base: u64, power: usize, enough: usize) -> Vec<(Big, usize)> {
    let mut bases = Vec::with_capacity(4);
    bases.push((Big { data: vec![base] }, power));
    loop {
        let (big, power) = bases.last().unwrap();
        if big.data.len() > enough / 2 + 1 {
            break;
        }
        let next = Big { data: big.data.iter().chain(big.data.iter()).map(|d| d * 2).collect() };
        let next_power = *power * 2;
        bases.push((next, next_power));
    }
    bases
}

fn chromaticity(temp: f64) -> f64 {
    -4.6070 * (1E9 / (temp * temp * temp)) + 2.9678 * (1E6 / (temp * temp)) + 0.09911 * (1E3 / temp) + 2_4.4063E-2
}

fn main() {
    for (big, power) in &grow(3, 5, 6) {
        println!("{:?} {power}", big.data);
    }
    println!("{:?} {:?} {}", chromaticity(5000.0), 1E-3f32, 2E2);
}
