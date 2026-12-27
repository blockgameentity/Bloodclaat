// A constant typed by a struct that keeps an associated type of `Self`: the trait cannot name that type, so it
// declares no such constant, and each type keeps its own, which is read there (`constant_table_read_per_type`).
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
