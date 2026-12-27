//! A `&'static dyn` of a value that is only a marker for a type, answered by a function of a trait that has no
//! receiver: protobuf's `_ProtobufTypeDynamic`.
use std::marker::PhantomData;

trait Wire: 'static {
    const WIDTH: u32;
    fn _dynamic() -> &'static dyn _Dynamic
    where
        Self: Sized;
}

trait _Dynamic: Send + Sync + 'static {
    fn width(&self) -> u32;
}

struct _DynamicImpl<T: Wire>(pub PhantomData<T>);

impl<T: Wire + Send + Sync> _Dynamic for _DynamicImpl<T> {
    fn width(&self) -> u32 {
        T::WIDTH
    }
}

struct Float;
struct Double;

impl Wire for Float {
    const WIDTH: u32 = 4;
    fn _dynamic() -> &'static dyn _Dynamic {
        &_DynamicImpl::<Float>(PhantomData)
    }
}

impl Wire for Double {
    const WIDTH: u32 = 8;
    fn _dynamic() -> &'static dyn _Dynamic {
        &_DynamicImpl::<Double>(PhantomData)
    }
}

fn wide<T: Wire>() -> bool {
    T::_dynamic().width() > 4
}

fn main() {
    println!("{} {}", Float::_dynamic().width(), Double::_dynamic().width());
    println!("{} {}", wide::<Float>(), wide::<Double>());
}
