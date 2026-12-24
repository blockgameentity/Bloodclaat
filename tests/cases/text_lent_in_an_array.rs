fn main() {
    let user = String::from("me");
    let lent = [user.as_str(), "x"];
    let listed = vec![&user[..], "y"];
    println!("{lent:?} {listed:?} {user}");
}
