use std::time::Duration;

fn main() {
    let mut v: Vec<Vec<u8>> = vec![vec![1]];
    let mut n = 0;
    v.resize_with(3, || {
        n += 1;
        vec![n]
    });
    v.resize_with(5, Vec::new);
    println!("{v:?} {n}");
    v.resize_with(1, Default::default);
    println!("{v:?}");
    let mut xs = vec![1, 2, 3, 4, 5];
    xs.splice(1..3, [9, 9, 9]);
    xs.splice(..0, vec![7].into_iter());
    xs.splice(xs.len().., [0]);
    xs.splice(..=1, []);
    println!("{xs:?}");
    for secs in [1.5, -1.0, f64::NAN, 1e30] {
        match Duration::try_from_secs_f64(secs) {
            Ok(d) => println!("{}", d.as_millis()),
            Err(_) => println!("bad"),
        }
    }
    let mut lists = vec![vec![1]];
    if let Some(last) = lists.last_mut() {
        last.push(2);
    }
    println!("{lists:?}");
}
