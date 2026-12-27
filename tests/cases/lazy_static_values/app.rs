// Statics made on first use as lazy_static! writes them, one lent by a function as `&'static`: x509-parser's
// oid_registry().
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Registry {
    names: HashMap<u32, (String, u8)>,
}

impl Registry {
    fn get(&self, id: u32) -> Option<&(String, u8)> {
        self.names.get(&id)
    }
}

macro_rules! lazy {
    ($name:ident: $of:ty = $made:expr) => {
        #[allow(non_camel_case_types)]
        pub struct $name {
            __private_field: (),
        }
        pub static $name: $name = $name { __private_field: () };
        impl std::ops::Deref for $name {
            type Target = $of;
            fn deref(&self) -> &$of {
                #[inline(always)]
                fn __static_ref_initialize() -> $of {
                    $made
                }
                #[inline(always)]
                fn __stability() -> &'static $of {
                    static LAZY: lazy_static::lazy::Lazy<$of> = lazy_static::lazy::Lazy::INIT;
                    LAZY.get(__static_ref_initialize)
                }
                __stability()
            }
        }
    };
}

lazy!(REGISTRY: Registry = {
    COUNT.lock().unwrap().push(1);
    Registry { names: [(1, ("one".to_string(), 7)), (2, ("two".to_string(), 8))].into_iter().collect() }
});
lazy!(SHORT: HashMap<u32, &'static str> = [(1, "o"), (2, "t")].into_iter().collect());
lazy!(COUNT: Mutex<Vec<u32>> = Mutex::new(Vec::new()));

pub fn registry() -> &'static Registry {
    &REGISTRY
}

fn named<'a>(id: u32, registry: &'a Registry) -> Result<&'a str, u32> {
    if let Some(x) = SHORT.get(&id) {
        return Ok(x);
    }
    registry.get(id).map(|x| x.0.as_str()).ok_or(id)
}

fn main() {
    println!("{:?} {:?} {:?}", named(1, registry()), named(3, registry()), registry().get(2));
    println!("{} {:?}", REGISTRY.names.len(), COUNT.lock().unwrap());
}
