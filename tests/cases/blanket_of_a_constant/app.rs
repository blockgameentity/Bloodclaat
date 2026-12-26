use base::{accepts, describe, FixedTag, Holder, Pair, Sequence, Tag, Tagged};

struct Certificate { serial: u32 }

impl<'a> Sequence<'a> for Certificate {
    fn fields(&self) -> usize { 3 }
}

/// Only its constant is read: there is no value of it.
struct Unmade;

impl<'a> Sequence<'a> for Unmade {
    fn fields(&self) -> usize { 0 }
}

struct Choice;

impl FixedTag for Choice {
    const TAG: Tag = Tag::Context(4);
}

pub fn run() -> String {
    let c = Certificate { serial: 9 };
    let mut out = format!("{} {} {:?} {:?}", c.serial, c.fields(), c.tag(), Pair(1, 2).tag());
    out += &format!(" {:?} {}", <Unmade as FixedTag>::TAG, <Unmade as FixedTag>::NAME);
    out += &format!(" {} {}", accepts::<Certificate>(Tag::Sequence), accepts::<Choice>(Tag::Sequence));
    out += &format!(" {} {} {}", describe(&c), describe(&Choice), describe(&7u32));
    let held = Holder { value: Choice, mode: 6 };
    let list = vec![Pair(1, 2)];
    out += &format!(" {:?} {} {:?} {:?}", held.tag(), held.fields(), held.value.tag(), list.tag());
    out += &format!(" {} {:?}", <Holder<Certificate> as FixedTag>::NAME, <Vec<Pair> as FixedTag>::TAG);
    out
}
