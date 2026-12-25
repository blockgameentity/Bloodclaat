//@ gap: rust_main: dyn_refused_and_only_called::Seven as dyn dyn_refused_and_only_called::Sized_
trait Named {
    fn id(&self) -> u32;
}

trait Sized_ {
    fn size(&self) -> u32;
}

impl<T: std::fmt::Display> Sized_ for T {
    fn size(&self) -> u32 {
        self.to_string().len() as u32
    }
}

struct Seven;

impl std::fmt::Display for Seven {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("seven")
    }
}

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
