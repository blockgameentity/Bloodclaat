// Blocks a macro made alike but for the function pointer an associated type names.
trait HasSpec {
    type SetValue;
    type BuilderFn;
    fn builder() -> Self::BuilderFn;
}

struct Spec<T>(&'static str, std::marker::PhantomData<T>);

impl<T> Spec<T> {
    fn new(name: &str) -> Spec<T> {
        Spec(if name.len() > 1 { "long" } else { "short" }, std::marker::PhantomData)
    }
}

macro_rules! object {
    ($name:ident) => {
        struct $name;

        impl HasSpec for $name {
            type SetValue = Self;
            type BuilderFn = fn(&str) -> Spec<Self>;

            fn builder() -> Self::BuilderFn {
                |name| Spec::new(name)
            }
        }
    };
}

macro_rules! wrapper {
    ($(struct $name:ident;)*) => {
        $(object!($name);)*
    };
}

wrapper! {
    struct Button;
}

wrapper! {
    struct Label;
}

wrapper! {
    struct Image;
}

pub fn run() -> String {
    let b = <Button as HasSpec>::builder()("b");
    let l = <Label as HasSpec>::builder()("lab");
    let i = <Image as HasSpec>::builder()("i");
    format!("{} {} {}\n", b.0, l.0, i.0)
}
