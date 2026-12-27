//@ gaps-in: memchr serde serde_core serde_json
//@ file-has: disk.blood fn read
//@ file-has: disk.blood fn Older.deserialize
//@ file-has: disk.blood pub struct Tally
//@ file-has: disk.blood pub struct Config
//@ file-lacks: disk.blood __Visitor
//@ file-lacks: disk.blood Show
//@ file-has: disk.derived.blood __Visitor
//@ file-has: disk.derived.blood of this module: Deserialize
//@ file-lacks: disk.derived.blood fn read
//@ file-lacks: main.blood __Visitor
//@ file-has: net.derived.blood __Visitor
// What a derive writes stands in a file beside its module's own. Two modules have a type of the same name, one derive goes over
// lines, one stands on the line of its type, one impl is written by hand, and a function has a type of its own.
mod disk;
mod net;

fn main() {
    println!("{:?}", disk::read(r#"{"path":"a","size":3,"old":{"n":4}}"#));
    println!("{:?}", disk::read(r#"{"path":"a"}"#));
    println!("{:?}", disk::read(r#"{"path":"a","size":"x","old":{"n":4}}"#));
    println!("{:?}", net::read(r#"{"port":80,"kind":"Fast"}"#));
    println!("{:?}", net::read(r#"{"port":80,"kind":"None"}"#));
    println!("{:?}", net::port(r#"{"port":81}"#));
    println!("{}", disk::total(&[1, 2, 3]));
}
