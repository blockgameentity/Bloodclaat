// A program that only computes and prints: `main` hands it the memory it needs and no other service.
//@ provides: std.sys.Host, rt.Mem
fn main() {
    let n: u32 = (1..=4).sum();
    println!("{n} {}", "done".len());
}
