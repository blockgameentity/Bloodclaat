// A field typed by a generic associated type of a parameter, `S::Of<T>`, as hybrid-array's `Array`
// holds `U::ArrayType<T>`.
//@ gap: impl Size: type parameter T
trait Size {
    type Of<T: Copy + Default + std::fmt::Debug>: Copy + std::fmt::Debug + Default + AsRef<[T]>;
}

struct Two;
struct Three;

impl Size for Two {
    type Of<T: Copy + Default + std::fmt::Debug> = [T; 2];
}

impl Size for Three {
    type Of<T: Copy + Default + std::fmt::Debug> = [T; 3];
}

struct Array<T: Copy + Default + std::fmt::Debug, U: Size> {
    items: U::Of<T>,
}

fn pair() -> Array<u8, Two> {
    Array { items: [1, 2] }
}

fn triple() -> Array<u32, Three> {
    Array { items: [3, 4, 5] }
}

fn main() {
    let a = pair();
    let b = triple();
    println!("{:?} {:?} {}", a.items, b.items, a.items.len() + b.items.len());
}
