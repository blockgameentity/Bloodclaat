//! What `as_ref` of an `S: AsRef<str>` lends is copied by `to_owned` and `to_string`, also in the copy of the function for
//! `S = &str`, where the value is the text itself.
struct W { v: Vec<String> }
fn a<S: AsRef<str>>(labels: &[S]) -> W { W { v: labels.iter().map(|l| l.as_ref().to_string()).collect() } }
fn c<S: AsRef<str>>(labels: &[S]) -> Vec<String> { let v: Vec<String> = labels.iter().map(|l| l.as_ref().to_owned()).collect(); v }
fn e<S: AsRef<str>>(labels: &[S]) -> Vec<String> { let mut v = Vec::new(); for i in 0..labels.len() { v.push(labels[i].as_ref().to_owned()); } v }
fn f<S: AsRef<str>>(labels: &[S]) -> Vec<String> { let mut v = Vec::new(); for i in labels { let x = i.as_ref().to_owned(); v.push(x); } v }

fn main() {
    let (names, own) = (["x", "y"], ["z".to_string()]);
    let mut kept = e(&names);
    kept[0].push('!');
    println!("{:?} {:?} {:?} {:?} {names:?}", a(&names).v, c(&names), kept, f(&names));
    println!("{:?} {:?} {:?} {:?} {own:?}", a(&own).v, c(&own), e(&own), f(&own));
}
