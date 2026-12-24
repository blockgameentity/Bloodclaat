// A constant typed by a struct that keeps an associated type of `Self`: no impl can name that type
// in its signature, so the constant is a gap and the program still loads.
//@ gap: associated type Ule
trait AsUle {
    type Ule;
}

struct Table<T: AsUle + 'static> {
    values: &'static [T::Ule],
}

trait Property: AsUle + Sized + 'static {
    const TABLE: &'static Table<Self>;
    const NAME: u32;
}

struct Category;

impl AsUle for Category {
    type Ule = u8;
}

impl Property for Category {
    const TABLE: &'static Table<Self> = &Table { values: &[1, 2] };
    const NAME: u32 = 7;
}

fn main() {
    println!("{}", <Category as Property>::NAME);
}
