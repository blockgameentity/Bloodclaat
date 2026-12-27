// A program that uses a crate kept beside it, by a path; both have a module of one name.
mod marks;

fn main() {
    println!("{} {}", tally::count(marks::ROW), tally::marks::is_mark('x'));
}
