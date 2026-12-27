// A derived `Debug` over a list of references to an associated type, as icu_provider's `DataRef`.
trait Marker {
    type Data: std::fmt::Debug + 'static;
}

#[derive(Debug)]
struct Words;
impl Marker for Words {
    type Data = String;
}

struct Lent<'a, M: Marker> {
    values: &'a [&'a M::Data],
}

impl<M: Marker> std::fmt::Debug for Lent<'_, M>
where
    M::Data: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lent").field("values", &self.values).finish()
    }
}

#[derive(Debug)]
struct Plain<'a, T> {
    items: &'a [&'a T],
}

fn shown<M: Marker>(values: &[&M::Data]) -> String {
    format!("{:?}", Lent::<M> { values })
}

fn main() {
    let (a, b) = ("a".to_string(), "b".to_string());
    let list = [&a, &b];
    println!("{:?}", shown::<Words>(&list[..]));
    println!("{:?}", Plain { items: &list[..] });
}
