// A macro that writes a type, a method of it and an impl for each name it is given: rustc says all of them
// are at the same place, and each type has its own.
macro_rules! features {
    ( $( { ($arch:expr) => $Name:ident }, )+ ) => {
        $(
            #[cfg(not(target_arch = $arch))]
            #[derive(Clone, Copy)]
            struct $Name(u32);

            impl $Name {
                const fn mask() -> u32 {
                    1 << (Shift::$Name as u32)
                }
            }

            impl Get<$Name> for Values {
                fn get(&self) -> Option<$Name> {
                    const MASK: u32 = $Name::mask();
                    const ALWAYS: bool = (STATIC & MASK) == MASK;
                    if ALWAYS {
                        return Some($Name(MASK + 1000));
                    }
                    if (self.0 & MASK) == MASK { Some($Name(MASK)) } else { None }
                }
            }
        )+

        #[repr(u32)]
        enum Shift {
            $( $Name, )+
        }
    };
}

const STATIC: u32 = 4;

struct Values(u32);

trait Get<T> {
    fn get(&self) -> Option<T>;
}

impl<A, B> Get<(A, B)> for Values
where
    Values: Get<A>,
    Values: Get<B>,
{
    fn get(&self) -> Option<(A, B)> {
        match (self.get(), self.get()) {
            (Some(a), Some(b)) => Some((a, b)),
            _ => None,
        }
    }
}

features! {
    { ("any") => Aes },
    { ("any") => Avx },
    { ("any") => Sse },
    { ("any") => Sha },
}

fn chosen(values: &Values) -> String {
    if let Some(both) = values.get() {
        let (sha, sse): (Sha, Sse) = both;
        format!("sha {} sse {}", sha.0, sse.0)
    } else if let Some(avx) = values.get() {
        let avx: Avx = avx;
        format!("avx {}", avx.0)
    } else {
        "none".to_string()
    }
}

fn main() {
    println!("{} {} {} {}", Aes::mask(), Avx::mask(), Sse::mask(), Sha::mask());
    for bits in [0, 1, 2, 8, 10] {
        println!("{bits}: {}", chosen(&Values(bits)));
    }
    let aes: Option<Aes> = Values(1).get();
    println!("{}", aes.is_some_and(|a| a.0 == 1));
}
