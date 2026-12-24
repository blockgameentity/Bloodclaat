// The `T` of `impl<T, N> Length<T> for Succ<N>` is in no type: the struct that keeps a
// `N::Store` says it with its own bound, `N: Length<T>`.
use std::marker::PhantomData;

trait Length<T> {
    type Store;
}

struct Zero;
struct Succ<N>(PhantomData<N>);

struct Nothing<T>(PhantomData<T>);

struct Cons<T, U> {
    head: T,
    tail: U,
}

impl<T> Length<T> for Zero {
    type Store = Nothing<T>;
}

impl<T, N: Length<T>> Length<T> for Succ<N> {
    type Store = Cons<T, N::Store>;
}

struct Array<T, N: Length<T>> {
    store: N::Store,
    kept: PhantomData<T>,
}

fn first(array: &Array<u8, Succ<Succ<Zero>>>) -> u8 {
    array.store.head + 10 * array.store.tail.head
}

fn main() {
    let store = Cons { head: 1, tail: Cons { head: 2, tail: Nothing(PhantomData) } };
    let array: Array<u8, Succ<Succ<Zero>>> = Array { store, kept: PhantomData };
    println!("{}", first(&array));
}
