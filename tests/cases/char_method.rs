// A `char` is a number in Blood: what a generic method, a passed-on parameter or a container shows
// of one is what Rust shows. `char_method_gap.rs` has the ways that are refused.
use std::fmt::{Debug, Display, Write};

struct C {
    n: u32,
}

impl C {
    fn put<T: Display>(&mut self, out: &mut String, v: T) {
        self.n += 1;
        write!(out, "{v}").unwrap();
    }
    fn shared<T: Display>(&self, v: T) {
        println!("shared {v} {}", self.n);
    }
    fn owned<T: Display>(self, v: T) {
        println!("owned {v} {}", self.n);
    }
    fn assoc<T: Display>(v: T) {
        println!("assoc {v}");
    }
    fn debug<T: Debug>(&mut self, v: T) {
        println!("debug {v:?}");
    }
}


fn via_impl(v: impl Display) {
    println!("impl {v}");
}


trait Show {
    fn show<T: Display>(&self, v: T);
}

impl Show for C {
    fn show<T: Display>(&self, v: T) {
        println!("trait {v}");
    }
}

fn first<T: Display>(v: T) {
    second(v);
}

fn second<T: Display>(v: T) {
    println!("through {v}");
}

struct Held<T>(Vec<T>);

impl<T: Display> Held<T> {
    fn later(&self) {
        for v in &self.0 {
            println!("later {v}");
        }
    }
}

trait Kind {
    fn kind(&self) -> &'static str;
}

impl Kind for char {
    fn kind(&self) -> &'static str {
        "a char"
    }
}

impl Kind for u32 {
    fn kind(&self) -> &'static str {
        "a number"
    }
}

fn kind<T: Kind>(v: T) {
    println!("{}", v.kind());
}


fn pair<T: Debug>(v: T) {
    println!("pair {v:?}");
}

fn main() {
    let mut c = C { n: 0 };
    let mut out = String::new();
    c.put(&mut out, ']');
    c.put(&mut out, 93u32);
    println!("{out}");
    c.shared('s');
    c.shared(115u32);
    C::assoc('a');
    c.debug('d');
    c.debug(Some('o'));
    c.debug(vec!['v']);
    c.debug(('t', 1u32));
    via_impl('i');
    c.show('r');
    first('p');
    let letter = 'l';
    c.shared(letter);
    for ch in "ab".chars() {
        c.shared(ch);
    }
    "cd".chars().for_each(|ch| c.shared(ch));
    Held(vec!['h']).later();
    Held(vec![104u32]).later();
    kind('k');
    println!("{} {}", 'k'.kind(), 107u32.kind());
    pair(Some('q'));
    pair(vec!['w']);
    pair(('e', 2u32));
    c.owned('z');
}
