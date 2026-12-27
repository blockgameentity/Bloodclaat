//@ gap-beside: Listed
// A trait of constants alone, for `&str`, `&[u8]`, `String` and whatever is lent.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    Bytes,
    Text,
    Flag,
}

trait Tagged {
    const TAG: Tag;
    const LONG: bool = false;
}

impl<T: Tagged> Tagged for &'_ T {
    const TAG: Tag = T::TAG;
    const LONG: bool = T::LONG;
}

impl Tagged for &'_ [u8] {
    const TAG: Tag = Tag::Bytes;
}

impl Tagged for &'_ str {
    const TAG: Tag = Tag::Text;
}

impl Tagged for String {
    const TAG: Tag = Tag::Text;
}

impl Tagged for bool {
    const TAG: Tag = Tag::Flag;
    const LONG: bool = true;
}

// One for a slice alone.
trait Kept {
    const KEPT: bool;
}

impl Kept for &'_ [u8] {
    const KEPT: bool = false;
}

// One that a list of its own says otherwise.
trait Listed {
    const AS: Tag;
}

impl Listed for &'_ [u8] {
    const AS: Tag = Tag::Bytes;
}

impl<T> Listed for Vec<T> {
    const AS: Tag = Tag::Flag;
}

trait DynTagged {
    fn tag(&self) -> Tag;
}

impl<T: Tagged> DynTagged for T {
    fn tag(&self) -> Tag {
        T::TAG
    }
}

fn check<T: Tagged>(found: Tag) -> Result<(), String> {
    if found == T::TAG { Ok(()) } else { Err(format!("{:?} is no {:?}", found, T::TAG)) }
}

fn main() {
    println!("{:?} {:?}", <&[u8] as Tagged>::TAG, <&str as Tagged>::TAG);
    println!("{:?} {:?} {}", <String as Tagged>::TAG, <&bool as Tagged>::TAG, <&&bool as Tagged>::LONG);
    println!("{:?} {:?}", check::<&[u8]>(Tag::Bytes), check::<&str>(Tag::Bytes));
    println!("{:?} {:?}", check::<String>(Tag::Text), check::<&bool>(Tag::Text));
    println!("{:?} {:?}", <&[u8] as Listed>::AS, <Vec<u8> as Listed>::AS);
    println!("{} {:?}", <&[u8] as Kept>::KEPT, true.tag());
}
