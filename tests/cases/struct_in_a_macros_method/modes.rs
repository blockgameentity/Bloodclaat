pub trait Backend {
    fn proc_block(&mut self, block: &mut [u8; 8]);
}

pub trait BlockClosure {
    fn call<B: Backend>(self, backend: &mut B) -> [u8; 8];
}

pub trait Encrypt {
    fn encrypt_with_backend(&self, f: impl BlockClosure) -> [u8; 8];
}

pub trait Decrypt {
    fn decrypt_with_backend(&self, f: impl BlockClosure) -> [u8; 8];
}

pub struct One(pub [u8; 8]);

impl BlockClosure for One {
    fn call<B: Backend>(self, backend: &mut B) -> [u8; 8] {
        let mut block = self.0;
        backend.proc_block(&mut block);
        block
    }
}

pub trait Named {
    fn name() -> &'static str;
}

#[macro_export]
macro_rules! both_ways {
    ($cipher:ident, $state:ident, $block:ident, encrypt: $enc:block decrypt: $dec:block) => {
        impl $crate::Encrypt for $cipher {
            fn encrypt_with_backend(&self, f: impl $crate::BlockClosure) -> [u8; 8] {
                struct EncBack<'a>(&'a $cipher);
                impl<'a> $crate::Backend for EncBack<'a> {
                    fn proc_block(&mut self, $block: &mut [u8; 8]) {
                        let $state: &$cipher = self.0;
                        $enc
                    }
                }
                f.call(&mut EncBack(self))
            }
        }
        impl $crate::Decrypt for $cipher {
            fn decrypt_with_backend(&self, f: impl $crate::BlockClosure) -> [u8; 8] {
                struct DecBack<'a>(&'a $cipher);
                impl<'a> $crate::Backend for DecBack<'a> {
                    fn proc_block(&mut self, $block: &mut [u8; 8]) {
                        let $state: &$cipher = self.0;
                        $dec
                    }
                }
                f.call(&mut DecBack(self))
            }
        }
    };
}
