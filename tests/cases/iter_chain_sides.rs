// Sides of a chain listed before it is walked, one with a closure handed by the name of its local.
struct R(u32);
fn main() {
    let a: Vec<u32> = vec![1, 2, 3];
    let n = [R(4), R(5)];
    let x: Vec<u32> = std::iter::once(76u32).chain((0..7).map(|i| 72 - 4 * i)).filter_map(|v| v.checked_sub(1)).collect();
    println!("{x:?}");
    let y: Vec<u32> = a.iter().map(|x| x + 1).chain(n.iter().map(|r| r.0)).collect();
    println!("{y:?}");
    let kept = |x: &&u32| **x > 1;
    for r in a.iter().chain(a.iter().filter(kept)) {
        println!("{r}");
    }
    let z: Vec<u32> = a.iter().flat_map(|b| a.iter().map(move |p| p + b).chain(n.iter().map(|i| i.0))).collect();
    println!("{z:?}");
    let t: u32 = a.iter().copied().take_while(|l| *l < 3).chain(a.iter().map(|x| x * 10)).sum();
    println!("{t}");
}
