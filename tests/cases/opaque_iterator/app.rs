use shapes::Run;

fn main() {
    let words = [3u32, 0, 7, 0];
    let run = Run::new(&words, 4);
    let last = run.previous().find(|w| **w != 0);
    println!("{:?}", last);
    let mut total = 0;
    for w in run.previous() {
        total = total * 10 + w;
    }
    println!("{total}");
}
