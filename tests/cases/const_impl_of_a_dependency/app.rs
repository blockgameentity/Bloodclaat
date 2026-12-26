use base::parts;

fn main() {
    let (value, width, max) = parts::total::<parts::Short>(&[1, 1]);
    println!("{value} {width} {max}");
}
