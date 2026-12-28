// Values set into a text right behind letters of more than one byte, in functions whose own names are made shorter: the
// translator compares what stands before a name, which may begin inside such a letter.
fn price(parts: &[&str], tax: u32) -> String {
    let sum: u32 = parts.iter().filter_map(|p| p.parse::<u32>().ok()).sum();
    let best = parts.iter().filter_map(|p| p.parse::<u32>().ok()).max();
    let first = parts.iter().find(|p| p.len() > 1).map(|p| p.to_uppercase());
    let total = sum + tax;
    format!("€{total} 語{sum} ü{tax} é{:?} 🦀{:?}", best, first)
}
fn said(name: String, other: String) -> (String, String) {
    let pair = (format!("ü move {name}, é: move {other}"), name + "ß" + &other);
    pair
}
fn main() {
    println!("{} | {}", price(&["1", "22", "ab", "7"], 3), price(&[], 0));
    println!("{:?}", said("ä".into(), "b".into()));
}
