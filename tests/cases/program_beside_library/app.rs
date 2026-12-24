// A program and a library of one name: `From` between their types, and types declared under one
// name in bodies of two modules, as serde_derive's visitors of two structs.
use std::marker::PhantomData;
use tool::encoder::CaseHack;
use tool::{Build, Marker, Seed, Source};

enum CaseHackArg {
    On,
    Off,
}

impl From<CaseHackArg> for CaseHack {
    fn from(value: CaseHackArg) -> Self {
        match value {
            CaseHackArg::On => CaseHack::Enabled,
            CaseHackArg::Off => CaseHack::Disabled,
        }
    }
}

struct Word(&'static str);

impl Source for Word {
    fn text(&self) -> String {
        self.0.to_string()
    }
}

mod first {
    pub struct Owner;
    pub struct Later;

    const _: () = {
        impl<'de> tool::Marker<'de> for Owner {
            fn go() {
                struct Field {
                    label: String,
                }
                impl<'de> tool::Build<'de> for Field {
                    fn build<S: tool::Source>(source: S) -> Field {
                        Field { label: source.text() + " first" }
                    }
                    fn label(&self) -> &str {
                        &self.label
                    }
                }
                tool::Seed::<Field>(std::marker::PhantomData).show(crate::Word("in"));
            }
        }
    };

    const _: () = {
        impl<'de> tool::Marker<'de> for Later {
            fn go() {
                struct Field {
                    label: String,
                }
                impl<'de> tool::Build<'de> for Field {
                    fn build<S: tool::Source>(source: S) -> Field {
                        Field { label: source.text() + " first again" }
                    }
                    fn label(&self) -> &str {
                        &self.label
                    }
                }
                tool::Seed::<Field>(std::marker::PhantomData).show(crate::Word("in"));
            }
        }
    };
}

mod second {
    pub struct Owner;
    pub struct Later;

    const _: () = {
        impl<'de> tool::Marker<'de> for Owner {
            fn go() {
                struct Field {
                    label: String,
                }
                impl<'de> tool::Build<'de> for Field {
                    fn build<S: tool::Source>(source: S) -> Field {
                        Field { label: source.text() + " second" }
                    }
                    fn label(&self) -> &str {
                        &self.label
                    }
                }
                tool::Seed::<Field>(std::marker::PhantomData).show(crate::Word("in"));
            }
        }
    };

    const _: () = {
        impl<'de> tool::Marker<'de> for Later {
            fn go() {
                struct Field {
                    label: String,
                }
                impl<'de> tool::Build<'de> for Field {
                    fn build<S: tool::Source>(source: S) -> Field {
                        Field { label: source.text() + " second again" }
                    }
                    fn label(&self) -> &str {
                        &self.label
                    }
                }
                tool::Seed::<Field>(std::marker::PhantomData).show(crate::Word("in"));
            }
        }
    };
}

struct Own(String);

impl<'de> Build<'de> for Own {
    fn build<S: Source>(source: S) -> Own {
        Own(source.text())
    }
    fn label(&self) -> &str {
        &self.0
    }
}

fn main() {
    let on: CaseHack = CaseHackArg::On.into();
    let off = CaseHack::from(CaseHackArg::Off);
    println!("{} {}", on.label(), off.label());
    Seed::<Own>(PhantomData).show(Word("own"));
    first::Owner::go();
    first::Later::go();
    second::Owner::go();
    second::Later::go();
}
