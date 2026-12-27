// A constant that lends a struct over an associated type of `Self`, read where only the type parameter
// is known: each type has its own, as icu_properties' `EnumeratedProperty::SINGLETON`.
trait Wide {
    fn wide(self) -> u32;
}

impl Wide for u8 {
    fn wide(self) -> u32 {
        self as u32
    }
}

impl Wide for u16 {
    fn wide(self) -> u32 {
        self as u32 * 2
    }
}

trait AsUle {
    type Ule: Copy + Wide;
}

struct Table<T: AsUle + 'static> {
    values: &'static [T::Ule],
    first: u32,
}

impl<T: AsUle> Table<T> {
    fn sum(&self) -> u32 {
        self.values.iter().map(|v| v.wide()).sum::<u32>() + self.first
    }
}

trait Property: AsUle + Sized + 'static {
    const TABLE: &'static Table<Self>;
    const NAME: u32;
}

struct Category;
struct Script;

impl AsUle for Category {
    type Ule = u8;
}

impl AsUle for Script {
    type Ule = u16;
}

impl Property for Category {
    const TABLE: &'static Table<Self> = &Table { values: &[1, 2], first: 10 };
    const NAME: u32 = 7;
}

impl Property for Script {
    const TABLE: &'static Table<Self> = &Table { values: &[300, 400, 500], first: 20 };
    const NAME: u32 = 8;
}

fn count<T: Property>() -> usize {
    T::TABLE.values.len()
}

fn first<T: Property>() -> u32 {
    T::TABLE.first + T::NAME
}

fn sum<T: Property>() -> u32 {
    T::TABLE.sum()
}

fn through<T: Property>() -> (usize, u32) {
    (count::<T>(), sum::<T>())
}

fn main() {
    println!("{} {}", count::<Category>(), count::<Script>());
    println!("{} {}", first::<Category>(), first::<Script>());
    println!("{} {}", sum::<Category>(), sum::<Script>());
    println!("{:?} {:?}", through::<Category>(), through::<Script>());
    println!("{} {}", Category::TABLE.values[1], Script::TABLE.values[2]);
}
