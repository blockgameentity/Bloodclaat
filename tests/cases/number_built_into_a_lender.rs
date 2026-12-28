// A struct built where a method lends a field out of it: its numbers say their type, which the parameter does not.
#[derive(Debug, Clone, Copy)]
struct Pair<K, V> { key: K, value: V }
impl<K, V> Pair<K, V> {
    fn key_ref(&self) -> &K { &self.key }
    fn value_ref(&self) -> &V { &self.value }
}

#[derive(Debug)]
enum Kept<T> { One(T), Two(T, T) }
impl<T> Kept<T> {
    fn last(&self) -> &T {
        match self {
            Kept::One(a) => a,
            Kept::Two(_, b) => b,
        }
    }
}

struct Named<T> { of: T }
struct Shown<'a, T> { of: &'a T }
impl<T> Named<T> {
    fn shown(&self) -> Shown<'_, T> { Shown { of: &self.of } }
}

fn main() {
    println!("{} {}", Pair { key: 7u8, value: -9i64 }.key_ref(), Pair { key: 7u8, value: -9i64 }.value_ref());
    println!("{} {}", Kept::One(300u16).last(), Kept::Two(1.5f32, 2.5).last());
    println!("{}", Named { of: 40u32 }.shown().of + 2);
}
