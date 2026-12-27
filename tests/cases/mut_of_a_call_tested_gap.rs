//@ gap: a `&mut` that a call gives, tested by `?` and written through
/// `let input = context.input_mut().downcast_mut::<T>().ok_or(..)?; input.field = ..`, as aws-sdk-s3's operations have it:
/// Blood hands no writable place back, so the function is a named gap and what is beside it stays.
use std::any::Any;

struct Input {
    mode: Option<u32>,
}

struct Erased {
    field: Box<dyn Any + Send + Sync>,
}

impl Erased {
    fn downcast_mut<T: Send + Sync + 'static>(&mut self) -> Option<&mut T> {
        self.field.downcast_mut()
    }
}

fn enable(erased: &mut Erased) -> Result<(), String> {
    let input = erased.downcast_mut::<Input>().ok_or("another type")?;
    if input.mode.is_none() {
        input.mode = Some(1);
    }
    Ok(())
}

fn main() {
    let mut erased = Erased { field: Box::new(Input { mode: None }) };
    println!("{:?}", enable(&mut erased));
    println!("{:?}", erased.field.downcast_ref::<Input>().map(|i| i.mode));
}
