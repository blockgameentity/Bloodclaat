//@ gap: associated constant of a type its trait leaves open
// The constant of `constant_table_read_per_type` said by an impl over a parameter: which one a read
// means is not worked out, and the function that reads it is a gap.
trait AsUle {
    type Ule: Copy;
}

struct Table<T: AsUle + 'static> {
    values: &'static [T::Ule],
    first: u32,
}

trait Property: AsUle + Sized + 'static {
    const TABLE: &'static Table<Self>;
}

struct Wrapped<T>(T);

impl<T> AsUle for Wrapped<T> {
    type Ule = u8;
}

impl<T: 'static> Property for Wrapped<T> {
    const TABLE: &'static Table<Self> = &Table { values: &[1, 2], first: 10 };
}

fn first<T: Property>() -> u32 {
    T::TABLE.first + T::TABLE.values.len() as u32
}

fn main() {
    println!("{}", first::<Wrapped<u32>>());
}
