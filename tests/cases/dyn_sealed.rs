// A trait that is implemented only by a blanket over a sealed one, as ring's `SecureRandom`, and one
// that nothing implements, as rustls' `CertCompressor` without its features.
mod random {
    mod sealed {
        pub trait Source {
            fn fill_impl(&self, out: &mut [u8]);
        }
    }

    pub trait Random: sealed::Source {
        fn fill(&self, out: &mut [u8]);
    }

    impl<T> Random for T
    where
        T: sealed::Source,
    {
        fn fill(&self, out: &mut [u8]) {
            self.fill_impl(out)
        }
    }

    pub struct Counting(pub u8);

    impl sealed::Source for Counting {
        fn fill_impl(&self, out: &mut [u8]) {
            for (i, b) in out.iter_mut().enumerate() {
                *b = self.0 + i as u8;
            }
        }
    }
}

trait Compressor {
    fn level(&self) -> u32;
}

struct Config {
    random: &'static dyn random::Random,
    compressors: Vec<&'static dyn Compressor>,
}

static COUNTING: random::Counting = random::Counting(5);

fn main() {
    let c = Config { random: &COUNTING, compressors: Vec::new() };
    let mut out = [0u8; 4];
    c.random.fill(&mut out);
    println!("{out:?}");
    println!("{}", c.compressors.iter().map(|x| x.level()).sum::<u32>());
}
