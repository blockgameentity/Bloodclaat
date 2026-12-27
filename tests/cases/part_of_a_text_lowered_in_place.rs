// Parts of a `String` made lower case where they are, the bounds taken out of a list of pairs by reference, as mime's
// `lower_ascii_with_params`.
#[derive(Clone, Copy)]
struct Indexed(usize, usize);

fn lower(s: &str, semi: usize, params: &[(Indexed, Indexed)]) -> String {
    let mut owned = s.to_owned();
    owned[..semi].make_ascii_lowercase();
    for &(ref name, ref value) in params {
        owned[name.0..name.1].make_ascii_lowercase();
        if &owned[name.0..name.1] == "charset" {
            owned[value.0..value.1].make_ascii_lowercase();
        }
    }
    owned
}

fn main() {
    let s = "TEXT/Plain; CharSet=UTF-8; Boundary=AbC";
    println!("{}", lower(s, 10, &[(Indexed(12, 19), Indexed(20, 25)), (Indexed(27, 35), Indexed(36, 39))]));
    let mut t = s.to_string();
    t[..4].make_ascii_lowercase();
    t[5..=6].make_ascii_uppercase();
    t[36..].make_ascii_uppercase();
    println!("{t}");
    let mut list = vec!["ONE".to_string(), "TWO".to_string()];
    list[1].make_ascii_lowercase();
    println!("{list:?}");
}
