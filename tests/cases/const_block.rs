// What a `bitflags`-like macro writes out: a public type whose storage and operations are in a
// type that only a `const _` block declares. Two of them in one module share that type's name.
trait Public {
    type Internal;
}

macro_rules! flags {
    ($name:ident: $($flag:ident = $bit:expr),*) => {
        struct $name(<$name as Public>::Internal);

        const _: () = {
            #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
            struct Internal(u32);

            impl Public for $name {
                type Internal = Internal;
            }

            impl Internal {
                fn empty() -> Internal {
                    Internal(0)
                }

                fn all() -> Internal {
                    Internal(0 $(| $bit)*)
                }

                fn bits(&self) -> u32 {
                    self.0
                }

                fn insert(&mut self, other: Internal) {
                    self.0 |= other.0;
                }

                fn names(&self) -> &'static str {
                    $(if self.0 & $bit != 0 {
                        return stringify!($flag);
                    })*
                    "none"
                }
            }

            impl std::fmt::Display for Internal {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "{}:{}", stringify!($name), self.names())
                }
            }

            impl Default for Internal {
                fn default() -> Internal {
                    Internal::empty()
                }
            }

            impl $name {
                fn empty() -> $name {
                    $name(Internal::default())
                }

                fn all() -> $name {
                    $name(Internal::all())
                }

                fn bits(&self) -> u32 {
                    self.0.bits()
                }

                fn insert(&mut self, bit: u32) {
                    self.0.insert(Internal(bit));
                }

                fn same(&self, other: &$name) -> bool {
                    self.0 == other.0
                }

                fn show(&self) -> String {
                    format!("{}", self.0)
                }
            }
        };
    };
}

flags!(Open: READ = 1, WRITE = 2);
flags!(Poll: IN = 4, OUT = 8);

// A struct and its methods declared inside a function, under the same name in two of them.
fn lengths(a: u32, b: u32) -> u32 {
    #[derive(Clone, Copy)]
    struct Span {
        from: u32,
        to: u32,
    }

    impl Span {
        fn len(&self) -> u32 {
            self.to - self.from
        }
    }

    let first = Span { from: a, to: b };
    let second = first;
    first.len() + second.len()
}

fn guarded(n: u32) -> u32 {
    struct Span(u32);

    impl Drop for Span {
        fn drop(&mut self) {
            println!("done {}", self.0);
        }
    }

    let span = Span(n);
    span.0 * 2
}

fn main() {
    let mut a = Open::empty();
    println!("{} {}", a.bits(), a.show());
    a.insert(2);
    println!("{} {} {}", a.bits(), a.show(), a.same(&Open::all()));
    a.insert(1);
    println!("{} {}", a.show(), a.same(&Open::all()));
    let p = Poll::all();
    println!("{} {}", p.bits(), p.show());
    let mut q = Poll::empty();
    q.insert(8);
    println!("{} {}", q.show(), q.same(&p));
    println!("{} {}", lengths(2, 9), guarded(21));
}
