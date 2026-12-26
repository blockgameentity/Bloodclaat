//! Locals lent to a C callback as its context: a struct of Rust's own layout, a `Vec` of tuples, a `String`, in a loop too.
use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn qsort_r(base: *mut c_void, n: usize, size: usize, compare: unsafe extern "C" fn(*const c_void, *const c_void, *mut c_void) -> c_int, context: *mut c_void);
    fn dl_iterate_phdr(each: Option<unsafe extern "C" fn(*mut c_void, usize, *mut c_void) -> c_int>, context: *mut c_void) -> c_int;
}

fn order(a: i32, b: i32) -> c_int {
    i32::from(a > b) - i32::from(a < b)
}

struct Query {
    limit: i32,
    turns: u32,
    first: Option<i32>,
    names: Vec<String>,
}

unsafe extern "C" fn by_query(a: *const c_void, b: *const c_void, data: *mut c_void) -> c_int {
    // SAFETY: two elements and the query.
    let (a, b, q) = unsafe { (a.cast::<i32>().read(), b.cast::<i32>().read(), &mut *(data as *mut Query)) };
    q.turns += 1;
    if a >= q.limit && q.first.is_none() {
        q.first = Some(q.limit);
        q.names.push(format!("limit {}", q.limit));
    }
    order(a, b)
}

unsafe extern "C" fn pairs(a: *const c_void, b: *const c_void, out: *mut c_void) -> c_int {
    // SAFETY: two elements and the list.
    let (a, b) = unsafe { (a.cast::<i32>().read(), b.cast::<i32>().read()) };
    let out = unsafe { &mut *out.cast::<Vec<(i32, i32)>>() };
    out.push((a.min(b), a.max(b)));
    order(b, a)
}

unsafe extern "C" fn text(_: *mut c_void, size: usize, arg: *mut c_void) -> c_int {
    if arg.is_null() {
        return 5;
    }
    // SAFETY: the `String` of `main`.
    let out = unsafe { &mut *arg.cast::<String>() };
    out.push_str(if size > 0 { "called" } else { "empty" });
    i32::from(out.len() < 20) * 7
}

fn query(limit: i32) -> Query {
    let mut list = [5, 3, 9, 1];
    let mut q = Query { limit, turns: 0, first: None, names: vec!["start".to_string()] };
    // SAFETY: four elements of four bytes, and a callback that knows the query.
    unsafe { qsort_r(list.as_mut_ptr().cast(), 4, 4, by_query, &mut q as *mut Query as *mut c_void) };
    println!("{list:?}");
    q
}

fn main() {
    for limit in [2, 100] {
        let q = query(limit);
        println!("{} {:?} {:?}", q.turns > 2, q.first, q.names);
    }
    let mut two = [1, 2];
    let mut out: Vec<(i32, i32)> = Vec::new();
    for _ in 0..2 {
        // SAFETY: two elements, and the list.
        unsafe { qsort_r(two.as_mut_ptr().cast(), 2, 4, pairs, (&raw mut out).cast()) };
    }
    println!("{two:?} {out:?}");
    let mut said = String::from("it is ");
    // SAFETY: the callback only appends to `said`.
    let answer = unsafe { dl_iterate_phdr(Some(text), (&raw mut said).cast()) };
    println!("{answer} {said}");
    // SAFETY: the callback looks for null.
    println!("{}", unsafe { dl_iterate_phdr(Some(text), std::ptr::null_mut()) });
}
