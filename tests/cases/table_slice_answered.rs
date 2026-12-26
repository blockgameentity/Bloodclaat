//! A list inside a constant table of lists answered as `&'static [T]`, as a property's values by
//! its name: found by binary search and by a walk, then searched and walked by the caller.

const AGES: &[(&str, &str)] = &[("1.1", "V1_1"), ("2.0", "V2_0")];

const VALUES: &[(&str, &[(&str, &str)])] = &[
    ("Age", AGES),
    ("Script", &[("arab", "Arabic"), ("grek", "Greek"), ("latn", "Latin")]),
];

type Values = &'static [(&'static str, &'static str)];

fn values(name: &str) -> Option<Values> {
    VALUES.binary_search_by_key(&name, |&(n, _)| n).ok().map(|i| VALUES[i].1)
}

fn found(name: &'static str) -> Result<Option<Values>, ()> {
    for &(n, list) in VALUES {
        if n == name {
            return Ok(Some(list));
        }
    }
    Ok(None)
}

fn value(list: Values, alias: &str) -> Option<&'static str> {
    list.binary_search_by_key(&alias, |&(a, _)| a).ok().map(|i| list[i].1)
}

fn main() {
    for name in ["Age", "Script", "Block"] {
        match values(name) {
            Some(list) => println!("{name}: {} {:?} {:?}", list.len(), value(list, "grek"), value(list, "2.0")),
            None => println!("{name}: none"),
        }
    }
    if let Ok(Some(list)) = found("Script") {
        for (alias, full) in list {
            print!("{alias}={full} ");
        }
        println!();
    }
}
