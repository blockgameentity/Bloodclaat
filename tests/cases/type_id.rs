use std::any::TypeId;

struct A;
struct B;

fn tag_a() -> TypeId {
    TypeId::of::<A>()
}

fn main() {
    let a = tag_a();
    println!("{}", a == TypeId::of::<A>());
    println!("{}", a == TypeId::of::<B>());
    println!("{}", TypeId::of::<Vec<u32>>() == TypeId::of::<Vec<u64>>());
}
