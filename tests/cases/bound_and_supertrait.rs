//! A trait asked of a parameter both by name, with what its associated type is, and again as the
//! supertrait of another bound, as `hmac` asks `BufferKindUser<BufferKind = Eager>` beside
//! `FixedOutputCore`.

#[derive(Clone, Default)]
struct Eager;

trait Buffered {
    type Kind: Clone;
    fn name(&self) -> &'static str;
}

trait Fixed: Buffered {
    fn size(&self) -> u64;
}

#[derive(Clone)]
struct Core(u64);

impl Buffered for Core {
    type Kind = Eager;
    fn name(&self) -> &'static str {
        "core"
    }
}

impl Fixed for Core {
    fn size(&self) -> u64 {
        self.0
    }
}

trait Wraps {
    type Inner: Clone;
    fn inner(&self) -> Self::Inner;
}

#[derive(Clone)]
struct Outer(u64);

impl Wraps for Outer {
    type Inner = Core;
    fn inner(&self) -> Core {
        Core(self.0 * 2)
    }
}

fn direct<D: Buffered<Kind = Eager> + Fixed>(d: &D) -> String {
    format!("{} {}", d.name(), d.size())
}

fn reversed<D: Fixed + Buffered<Kind = Eager>>(d: &D) -> String {
    format!("{} {}", d.size(), d.name())
}

fn through<D>(d: &D) -> String
where
    D: Wraps,
    D::Inner: Fixed + Buffered<Kind = Eager>,
{
    let inner = d.inner();
    format!("{} {}", inner.name(), inner.size())
}

fn main() {
    println!("{}", direct(&Core(3)));
    println!("{}", reversed(&Core(4)));
    println!("{}", through(&Outer(5)));
}
