// A derived `Default` of a struct generic over its storage, which is an array.
#[derive(Default)]
struct Unit<Storage> {
    storage: Storage,
    set: u32,
}

fn made() -> Unit<[u8; 4]> {
    Default::default()
}

fn main() {
    let u = made();
    println!("{:?} {}", u.storage, u.set);
}
