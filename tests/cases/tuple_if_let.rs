fn main() {
    let mut it = vec![1u32, 2, 3, 0, 5].into_iter();
    if let (Some(n), Some(m)) = (it.next(), it.next()) {
        println!("got {} {}", n, m);
    }
    let v = if let (Some(n), Some(0)) = (it.next(), it.next()) { n } else { 7 };
    println!("{}", v);
    if let (Some(x), _) = (it.next(), v) {
        println!("last {}", x);
    } else {
        println!("none");
    }
}
