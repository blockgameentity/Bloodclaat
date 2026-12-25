// Only a blanket over a program trait implements `Sized_`: its enum holds what is turned into it.
trait Named {
    fn id(&self) -> u32;
}

trait Sized_ {
    fn size(&self) -> u32;
}

impl<T: Named> Sized_ for T {
    fn size(&self) -> u32 {
        self.id()
    }
}

struct Seven;

impl Named for Seven {
    fn id(&self) -> u32 {
        7
    }
}

struct Held {
    value: std::sync::Arc<dyn Sized_>,
}

fn size(held: &Held) -> u32 {
    held.value.size()
}

fn main() {
    println!("{}", size(&Held { value: std::sync::Arc::new(Seven) }));
}
