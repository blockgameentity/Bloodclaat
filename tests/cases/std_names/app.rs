pub fn run() -> String {
    let mut all = vec![1u32, 2, 3];
    for x in all.iter_mut() {
        *x = base::twice(*x);
    }
    format!("{all:?}")
}
