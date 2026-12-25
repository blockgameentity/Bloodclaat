// A function generic over `AsRef<str>` given a list of `&String`, which keeps its own copy of each
// text beside a number, as clap's did_you_mean does.
fn picked<T: AsRef<str>, I: IntoIterator<Item = T>>(v: &str, all: I) -> Vec<String> {
    let mut kept: Vec<(u64, String)> = Vec::new();
    for pv in all {
        if pv.as_ref().starts_with(v) {
            kept.push((pv.as_ref().len() as u64, pv.as_ref().to_owned()));
        }
    }
    kept.into_iter().map(|(_, pv)| pv).collect()
}

fn main() {
    let (a, b, c) = ("alpha".to_string(), "beta".to_string(), "alps".to_string());
    println!("{:?}", picked("al", vec![&a, &b, &c]));
    println!("{:?}", picked("a", ["ab", "cd"]));
}
