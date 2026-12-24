// A closure that answers a chain, written where each call stands: what it runs, runs at the call.
fn main() {
    let v = vec![1u32, 5, 9, 12];
    let low = 4;
    let mine = || {
        v.iter().filter(|x| {
            println!("look {x}");
            **x > low
        })
    };
    let n: u32 = mine().sum();
    println!("{n} {}", mine().count());
    for r in mine().take(2) {
        println!("{r}");
    }
    let of = |k: u32| v.iter().filter(move |x| **x > k).map(|x| x * 2);
    println!("{:?}", of(1).collect::<Vec<_>>());
    println!("{}", mine().any(|x| *x == 9));
}
