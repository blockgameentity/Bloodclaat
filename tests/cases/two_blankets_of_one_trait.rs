//! Two blankets of one trait, each for its own argument, over types that both cover: as vsimd's `Scalable<V128>` and
//! `Scalable<V256>`. The default method, a method with a constant of its own and a generic caller.
#[derive(Clone, Copy, Debug)] pub struct V1(u64);
#[derive(Clone, Copy, Debug)] pub struct V2(u64, u64);
pub trait Set0: Copy { fn name(self) -> &'static str; }
#[derive(Clone, Copy)] pub struct Small; #[derive(Clone, Copy)] pub struct Wide;
impl Set0 for Small { fn name(self) -> &'static str { "small" } }
impl Set0 for Wide { fn name(self) -> &'static str { "wide" } }
pub trait Narrow: Set0 { fn shl1(self, a: V1, by: u32) -> V1 { V1(a.0 << by) } } impl Narrow for Small {} impl Narrow for Wide {}
pub trait Broad: Set0 { fn shl2(self, a: V2, by: u32) -> V2 { V2(a.0 << by, a.1 << by) } } impl Broad for Small {} impl Broad for Wide {}
pub trait Scale<V: Copy>: Set0 {
    fn both(self, a: V, b: V) -> V;
    fn shl<const N: u32>(self, a: V) -> V;
    fn twice(self, a: V) -> V { self.both(a, a) }
}
impl<S: Narrow> Scale<V1> for S {
    fn both(self, a: V1, b: V1) -> V1 { V1(a.0 & b.0) }
    fn shl<const N: u32>(self, a: V1) -> V1 { self.shl1(a, N) }
}
impl<S: Broad> Scale<V2> for S {
    fn both(self, a: V2, b: V2) -> V2 { V2(a.0 & b.0, a.1 & b.1) }
    fn shl<const N: u32>(self, a: V2) -> V2 { self.shl2(a, N) }
}
fn run<V: Copy, S: Scale<V>>(s: S, a: V, b: V) -> V { s.shl::<3>(s.twice(s.both(a, b))) }
fn wide<S: Scale<V2>>(s: S) -> V2 { s.both(V2(12, 9), V2(4, 8)) }
fn main() {
    println!("{:?} {:?}", run(Small, V1(6), V1(3)), run(Small, V2(6, 5), V2(3, 4)));
    println!("{:?} {:?} {}", run(Wide, V1(7), V1(5)), run(Wide, V2(1, 5), V2(3, 4)), Wide.name());
    println!("{:?} {:?} {:?}", wide(Wide), Small.both(V1(9), V1(1)), Small.both(V2(9, 1), V2(1, 1)));
}
