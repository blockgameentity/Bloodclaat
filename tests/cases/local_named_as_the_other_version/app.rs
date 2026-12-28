//! Locals called as a crate of which there are two versions: the number a second one gets must not make it the module of
//! the other version, as hmac's `digest` beside the crate `digest` in 0.10 and 0.11.
fn grown(by: u32) -> u32 {
    let mut shapes = shapes::unit();
    old_shapes::Grow::grow(&mut shapes, by);
    let mut shapes = shapes + old_shapes::unit();
    shapes::Grow::grow(&mut shapes, by);
    old_shapes::Grow::grow(&mut shapes, by + 1);
    let shapes = (shapes, old_shapes::unit(), shapes::unit());
    shapes.0 * 100 + shapes.1 * 10 + shapes.2
}

fn main() {
    println!("{} {}", grown(3), grown(5));
}
