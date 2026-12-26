fn main() {
    let mut held = slab::empty();
    let a = held.insert("one");
    let b = held.insert("two");
    println!("{a} {b} {}", slab::len(&held));
    println!("{:?} {:?}", held.remove(a), held.remove(a));
    println!("{} {}", slab::len(&held), slab::borrow(&held));
    println!("{:?} {:?}", slab::item(&held, a), slab::item(&held, slab::at::next(a)));
}
