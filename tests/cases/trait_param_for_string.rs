// A generic impl of a trait with a defaulted parameter for `String`, as serde_core's
// `IntoDeserializer<E>`: a caller gets it for the type it names, not the default.
trait Fail {
    fn code() -> u32;
}

struct Own;
impl Fail for Own {
    fn code() -> u32 {
        1
    }
}

struct Other;
impl Fail for Other {
    fn code() -> u32 {
        2
    }
}

struct Held<E> {
    text: String,
    marker: std::marker::PhantomData<E>,
}

impl<E: Fail> Held<E> {
    fn read(self) -> u32 {
        E::code() + self.text.len() as u32
    }
}

trait Into2<E: Fail = Own> {
    type Out;
    fn into2(self) -> Self::Out;
}

impl<E: Fail> Into2<E> for String {
    type Out = Held<E>;
    fn into2(self) -> Held<E> {
        Held { text: self, marker: std::marker::PhantomData }
    }
}

fn own(s: String) -> u32 {
    let h: Held<Own> = s.into2();
    h.read()
}

fn other(s: String) -> u32 {
    let h: Held<Other> = s.into2();
    h.read()
}

fn main() {
    println!("{} {}", own("abc".to_string()), other("abcd".to_string()));
}
