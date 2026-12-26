//! Impls of one trait for one type that differ in what a pointer argument points at, blankets and
//! one written out, as glib's containers from slices: Blood has one impl per trait and type, so each
//! call goes to the function of its own.
struct List;
struct Array;
struct Other;

trait FromHeld<P>: Sized {
    fn count(v: &[Self]) -> u32;
    fn name() -> String;
}

trait Flat: Copy {
    fn flat(self) -> u32;
}

#[derive(Clone, Copy)]
struct One(u32);

impl Flat for One {
    fn flat(self) -> u32 {
        self.0
    }
}

impl<T: Flat> FromHeld<*mut List> for T {
    fn count(v: &[T]) -> u32 {
        v.len() as u32
    }
    fn name() -> String {
        String::from("list")
    }
}

impl<T: Flat> FromHeld<*mut Array> for T {
    fn count(v: &[T]) -> u32 {
        v.len() as u32 + 100
    }
    fn name() -> String {
        String::from("array")
    }
}

impl FromHeld<*mut Other> for One {
    fn count(v: &[One]) -> u32 {
        v.len() as u32 + 200
    }
    fn name() -> String {
        String::from("other")
    }
}

fn listed<T: FromHeld<*mut List>>(v: &[T]) -> String {
    format!("{} {}", T::count(v), T::name())
}

fn arrayed<T: FromHeld<*mut Array>>(v: &[T]) -> String {
    format!("{} {}", T::count(v), <T as FromHeld<*mut Array>>::name())
}

pub fn run() -> String {
    let v = [One(1), One(2)];
    let a = <One as FromHeld<*mut List>>::count(&v);
    let b = <One as FromHeld<*mut Array>>::count(&v);
    let c = <One as FromHeld<*mut Other>>::count(&v);
    let n = <One as FromHeld<*mut Other>>::name();
    format!("{a} {b} {c} {n} {} {} {}", listed(&v), arrayed(&v), v[0].flat())
}
