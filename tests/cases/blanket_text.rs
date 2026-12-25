//! A blanket over what implements another trait next to impls of its own for text Blood spells
//! the same, as similar's `DiffableStrRef` over `str`, `String` and `Cow<str>`.

use std::borrow::Cow;

trait Text {
    fn count(&self) -> usize;
}

impl Text for str {
    fn count(&self) -> usize {
        self.len()
    }
}

trait TextRef {
    type Out: Text + ?Sized;
    fn as_text(&self) -> &Self::Out;
}

impl<T: Text + ?Sized> TextRef for T {
    type Out = T;
    fn as_text(&self) -> &T {
        self
    }
}

impl TextRef for String {
    type Out = str;
    fn as_text(&self) -> &str {
        self.as_str()
    }
}

impl TextRef for Cow<'_, str> {
    type Out = str;
    fn as_text(&self) -> &str {
        self.as_ref()
    }
}

fn main() {
    let owned = String::from("owned");
    let cow: Cow<str> = Cow::Borrowed("cow");
    let slice: &str = "slice";
    println!("{} {} {}", slice.as_text().count(), owned.as_text().count(), cow.as_text().count());
}
