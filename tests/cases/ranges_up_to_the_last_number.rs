// Ranges to the greatest number of their type, stepped by position: reversed, zipped, enumerated and counted.
fn last_of<T: Copy>(list: &[T]) -> T {
    *list.last().unwrap()
}

fn at<T: Copy>(list: &[T], n: usize) -> T {
    *list.get(n).expect("one there")
}

fn backwards(high: u8) -> (usize, u32, Option<u8>) {
    let mut seen = 0;
    let mut sum = 0;
    let mut last = None;
    for x in (0..=high).rev() {
        seen += 1;
        sum += x as u32;
        last = Some(x);
    }
    (seen, sum, last)
}

fn signed(low: i8, high: i8) -> Vec<i8> {
    let mut out = Vec::new();
    for (n, x) in (low..=high).enumerate().skip(1) {
        if n < 4 {
            out.push(x);
        }
    }
    for x in (low..=high).rev().take(2) {
        out.push(x);
    }
    out
}

fn main() {
    let names: Vec<u32> = (100..400).collect();
    let mut total = 0u64;
    for (a, b) in names.iter().zip(0..=255) {
        let b: i32 = b;
        total += *a as u64 * b as u64;
    }
    println!("{total}");
    for a in (0..=7).rev() {
        print!("{a} ");
    }
    println!();
    println!("{:?} {:?}", backwards(255), backwards(0));
    println!("{:?} {:?} {:?}", signed(-128, 127), signed(3, -4), signed(-1, -1));
    for (a, b) in names.iter().zip((3..=250u8).rev()).skip(245) {
        print!("{a} {b}, ");
    }
    println!();
    println!("{} {}", last_of(&[1.5, 2.5]), at(&['a', 'b'], 1));
}
