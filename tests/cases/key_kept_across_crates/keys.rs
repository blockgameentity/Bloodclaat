// A key that keeps whatever lends its bytes beside a `&'static dyn`, as ring's `UnparsedPublicKey`, and a digest that
// begins with the zeros of a constant declared in the function.
pub mod signature {
    pub trait Verify: Sync {
        fn verify(&self, key: &[u8], message: &[u8]) -> Result<(), ()>;
    }

    pub struct Sum(pub u8);

    impl Verify for Sum {
        fn verify(&self, key: &[u8], message: &[u8]) -> Result<(), ()> {
            if key.iter().chain(message).fold(self.0, |a, b| a.wrapping_add(*b)) == 0 { Ok(()) } else { Err(()) }
        }
    }

    pub static SUM: Sum = Sum(1);

    #[derive(Clone, Copy)]
    pub struct Unparsed<B> {
        algorithm: &'static dyn Verify,
        bytes: B,
    }

    impl<B> AsRef<[u8]> for Unparsed<B>
    where
        B: AsRef<[u8]>,
    {
        fn as_ref(&self) -> &[u8] {
            self.bytes.as_ref()
        }
    }

    impl<B> Unparsed<B> {
        pub fn new(algorithm: &'static dyn Verify, bytes: B) -> Self {
            Self { algorithm, bytes }
        }
        pub fn verify(&self, message: &[u8]) -> Result<(), ()>
        where
            B: AsRef<[u8]>,
        {
            self.algorithm.verify(self.bytes.as_ref(), message)
        }
    }
}

mod padding {
    pub mod pss {
        use crate::Context;

        fn pss_digest(salt: &[u8]) -> Vec<u8> {
            const PREFIX_ZEROS: [u8; 8] = [0u8; 8];
            let mut ctx = Context::new();
            ctx.update(&PREFIX_ZEROS);
            ctx.update(salt);
            ctx.finish()
        }

        pub fn encode(salt: &[u8]) -> Vec<u8> {
            pss_digest(salt)
        }
    }
}

#[derive(Clone)]
pub struct Context {
    seen: Vec<u8>,
}

impl Context {
    fn new() -> Self {
        Context { seen: Vec::new() }
    }
    fn update(&mut self, data: &[u8]) {
        self.seen.extend_from_slice(data);
    }
    fn finish(self) -> Vec<u8> {
        self.seen
    }
}

pub fn encode(salt: &[u8]) -> Vec<u8> {
    padding::pss::encode(salt)
}
