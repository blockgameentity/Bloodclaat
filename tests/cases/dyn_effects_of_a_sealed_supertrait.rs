use std::sync::atomic::{AtomicU32, Ordering};

static FILLED: AtomicU32 = AtomicU32::new(0);

// What a method of a trait in another module needs, called through a `dyn` of the trait over it.
mod sealed {
    pub trait Source {
        fn fill_impl(&self, into: &mut [u8]) -> Result<(), String>;
    }
}

pub trait Source: sealed::Source {
    fn fill(&self, into: &mut [u8]) -> Result<(), String>;
}

impl<T: sealed::Source> Source for T {
    fn fill(&self, into: &mut [u8]) -> Result<(), String> {
        self.fill_impl(into)
    }
}

struct Counter;

impl sealed::Source for Counter {
    fn fill_impl(&self, into: &mut [u8]) -> Result<(), String> {
        for b in into.iter_mut() {
            *b = FILLED.fetch_add(1, Ordering::SeqCst) as u8;
        }
        Ok(())
    }
}

struct Fixed {
    byte: u8,
}

impl sealed::Source for Fixed {
    fn fill_impl(&self, into: &mut [u8]) -> Result<(), String> {
        if into.len() > 3 {
            return Err(format!("{} is too long", into.len()));
        }
        into.fill(self.byte);
        Ok(())
    }
}

fn filled(from: &dyn Source, len: usize) -> Result<Vec<u8>, String> {
    let mut made = vec![0; len];
    from.fill(&mut made)?;
    Ok(made)
}

fn sealed_filled(from: &dyn sealed::Source) -> Vec<u8> {
    let mut made = vec![9; 2];
    let _ = from.fill_impl(&mut made);
    made
}

pub fn run() -> String {
    let fixed = Fixed { byte: 5 };
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        filled(&Counter, 3),
        filled(&fixed, 2),
        filled(&fixed, 4),
        filled(&Counter, 1),
        sealed_filled(&Counter),
        sealed_filled(&fixed),
    )
}
