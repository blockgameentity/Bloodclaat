// A blanket block for everything that hashes, called on a wrapper around a hash function that is declared
// in another module, through a struct that is generic over it, as digest's `Digest` for `CoreWrapper`.
mod digest {
    pub trait Marker {}

    pub trait Sized2 {
        type Size: Number;
    }

    pub trait Number {
        const N: usize;
    }

    pub trait Update {
        fn update(&mut self, data: &[u8]);
    }

    pub trait Reset {
        fn reset(&mut self);
    }

    pub trait FixedOutput: Sized2 + Sized {
        fn finalize_into(self, out: &mut Vec<u8>);
        fn finalize_fixed(self) -> Vec<u8> {
            let mut out = vec![0; <Self::Size as Number>::N];
            self.finalize_into(&mut out);
            out
        }
    }

    pub trait FixedOutputReset: FixedOutput {
        fn finalize_into_reset(&mut self, out: &mut Vec<u8>);
        fn finalize_fixed_reset(&mut self) -> Vec<u8> {
            let mut out = vec![0; <Self::Size as Number>::N];
            self.finalize_into_reset(&mut out);
            out
        }
    }

    pub trait Digest: Sized2 {
        fn new() -> Self;
        fn update(&mut self, data: impl AsRef<[u8]>);
        fn finalize(self) -> Vec<u8>;
        fn finalize_reset(&mut self) -> Vec<u8>
        where
            Self: FixedOutputReset;
        fn reset(&mut self)
        where
            Self: Reset;
        fn output_size() -> usize;
        fn digest(data: impl AsRef<[u8]>) -> Vec<u8>;
    }

    impl<D: FixedOutput + Default + Update + Marker> Digest for D {
        fn new() -> Self {
            Self::default()
        }
        fn update(&mut self, data: impl AsRef<[u8]>) {
            Update::update(self, data.as_ref());
        }
        fn finalize(self) -> Vec<u8> {
            FixedOutput::finalize_fixed(self)
        }
        fn finalize_reset(&mut self) -> Vec<u8>
        where
            Self: FixedOutputReset,
        {
            FixedOutputReset::finalize_fixed_reset(self)
        }
        fn reset(&mut self)
        where
            Self: Reset,
        {
            Reset::reset(self)
        }
        fn output_size() -> usize {
            Self::Size::N
        }
        fn digest(data: impl AsRef<[u8]>) -> Vec<u8> {
            let mut hasher = Self::default();
            hasher.update(data.as_ref());
            hasher.finalize()
        }
    }
}

mod wrapper {
    use super::digest::{FixedOutput, FixedOutputReset, Marker, Number, Reset, Sized2, Update};

    pub trait Core: Clone + Default {
        type Size: Number;
        fn block(&mut self, data: &[u8]);
        fn end(&mut self, out: &mut Vec<u8>);
    }

    #[derive(Clone, Default)]
    pub struct Wrapper<T: Core> {
        core: T,
        buffer: Vec<u8>,
    }

    impl<T: Core> Marker for Wrapper<T> {}

    impl<T: Core> Sized2 for Wrapper<T> {
        type Size = T::Size;
    }

    impl<T: Core> Update for Wrapper<T> {
        fn update(&mut self, data: &[u8]) {
            self.buffer.extend_from_slice(data);
            while self.buffer.len() >= 4 {
                let block: Vec<u8> = self.buffer.drain(..4).collect();
                self.core.block(&block);
            }
        }
    }

    impl<T: Core> Reset for Wrapper<T> {
        fn reset(&mut self) {
            self.core = T::default();
            self.buffer.clear();
        }
    }

    impl<T: Core> FixedOutput for Wrapper<T> {
        fn finalize_into(mut self, out: &mut Vec<u8>) {
            self.core.block(&self.buffer);
            self.core.end(out);
        }
    }

    impl<T: Core> FixedOutputReset for Wrapper<T> {
        fn finalize_into_reset(&mut self, out: &mut Vec<u8>) {
            self.core.block(&self.buffer);
            self.core.end(out);
            Reset::reset(self);
        }
    }
}

mod sums {
    use super::digest::Number;
    use super::wrapper::{Core, Wrapper};

    #[derive(Clone, Default)]
    pub struct Two;
    impl Number for Two {
        const N: usize = 2;
    }

    #[derive(Clone, Default)]
    pub struct SumCore {
        sum: u32,
    }

    impl Core for SumCore {
        type Size = Two;
        fn block(&mut self, data: &[u8]) {
            let at = data.as_ptr();
            for i in 0..data.len() {
                let b = unsafe { at.add(i).read_unaligned() };
                self.sum = self.sum.wrapping_mul(31).wrapping_add(b as u32);
            }
        }
        fn end(&mut self, out: &mut Vec<u8>) {
            out[0] = self.sum as u8;
            out[1] = (self.sum >> 8) as u8;
        }
    }

    pub type Sum = Wrapper<SumCore>;
}

mod sink {
    use super::digest::Digest;

    pub struct HashSink<D> {
        hasher: D,
        len: u64,
    }

    impl<D: Digest> HashSink<D> {
        pub fn new() -> Self {
            HashSink { hasher: D::new(), len: 0 }
        }
        pub fn finalize(self) -> (Vec<u8>, u64) {
            (self.hasher.finalize(), self.len)
        }
    }

    impl<D: Digest> std::io::Write for HashSink<D> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.hasher.update(buf);
            self.len += buf.len() as u64;
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

use digest::Digest;
use std::io::Write;

fn main() {
    let mut sink = sink::HashSink::<sums::Sum>::new();
    sink.write_all(b"hello, ").unwrap();
    sink.write_all(b"world").unwrap();
    println!("{:?}", sink.finalize());
    println!("{:?} {}", sums::Sum::digest(b"hello, world"), sums::Sum::output_size());
    let mut hasher = sums::Sum::new();
    hasher.update("abc");
    println!("{:?}", hasher.finalize_reset());
    hasher.update(&[1u8, 2, 3]);
    Digest::reset(&mut hasher);
    hasher.update(b"abc");
    println!("{:?}", hasher.finalize());
}
