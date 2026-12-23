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
    println!("{}", asked());
}

struct Tag<T>(T);

trait Named {
    fn kind(&self, ask: Tag<()>) -> Tag<TypeId>;
}

impl Named for A {
    fn kind(&self, _ask: Tag<()>) -> Tag<TypeId> {
        Tag(TypeId::of::<A>())
    }
}

#[allow(dead_code)]
fn asked() -> bool {
    A.kind(Tag(())).0 == tag_a()
}
