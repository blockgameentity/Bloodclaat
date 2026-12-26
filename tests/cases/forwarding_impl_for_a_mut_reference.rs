// `impl<T: Hook> Hook for &mut T` that only hands on, with an associated type, as similar's `DiffHook`
// and serde's `SeqAccess`: what a function given the `&mut` writes is the owner's.
trait Hook {
    type Error;
    fn equal(&mut self, old: u32, new: u32) -> Result<(), Self::Error>;
    fn finish(&mut self) -> u32;
}

impl<'a, D: Hook + 'a> Hook for &'a mut D {
    type Error = D::Error;
    fn equal(&mut self, old: u32, new: u32) -> Result<(), Self::Error> {
        (*self).equal(old, new)
    }
    fn finish(&mut self) -> u32 {
        (**self).finish()
    }
}

struct Count {
    seen: Vec<u32>,
}

impl Hook for Count {
    type Error = String;
    fn equal(&mut self, old: u32, new: u32) -> Result<(), String> {
        if old > new {
            return Err(format!("{old} after {new}"));
        }
        self.seen.push(new - old);
        Ok(())
    }
    fn finish(&mut self) -> u32 {
        self.seen.iter().sum()
    }
}

fn drive(hook: &mut Count, to: u32) -> Result<u32, String> {
    for i in 0..to {
        hook.equal(i, i * 3)?;
    }
    Ok(hook.finish())
}

fn main() {
    let mut c = Count { seen: Vec::new() };
    println!("{:?}", drive(&mut c, 4));
    println!("{:?} {:?}", c.equal(5, 2), c.seen);
}
