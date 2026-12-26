// An Option of a reference in a list of &dyn: the trait is implemented for Option<T> and for &T.
trait ToSql {
    fn sql(&self) -> String;
}
impl ToSql for String {
    fn sql(&self) -> String {
        format!("'{self}'")
    }
}
impl ToSql for i64 {
    fn sql(&self) -> String {
        self.to_string()
    }
}
impl<T: ToSql + ?Sized> ToSql for &T {
    fn sql(&self) -> String {
        (**self).sql()
    }
}
impl<T: ToSql> ToSql for Option<T> {
    fn sql(&self) -> String {
        match self {
            Some(v) => v.sql(),
            None => "NULL".to_string(),
        }
    }
}
fn query(params: &[&dyn ToSql]) -> String {
    params.iter().map(|p| p.sql()).collect::<Vec<_>>().join(",")
}
fn history(args: &[String]) -> String {
    let mut repo = None;
    let limit = 30i64;
    let mut a = args.iter();
    while let Some(v) = a.next() {
        match v.as_str() {
            "--runs" => {}
            _ => repo = Some(v),
        }
    }
    let count: Option<i64> = Some(limit + 1);
    query(&[&repo, &repo, &limit, &count])
}
fn main() {
    println!("{}", history(&["--runs".to_string(), "own/repo".to_string()]));
    println!("{}", history(&[]));
}
