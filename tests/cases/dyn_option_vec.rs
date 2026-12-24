// `Option` and `Vec` as a `dyn` of the program's trait, by blocks over whatever they hold, as
// rusqlite's `ToSql`.
trait ToSql {
    fn to_sql(&self) -> String;
}

impl ToSql for i64 {
    fn to_sql(&self) -> String {
        format!("int {self}")
    }
}

impl ToSql for String {
    fn to_sql(&self) -> String {
        format!("text {self}")
    }
}

impl<T: ToSql> ToSql for Option<T> {
    fn to_sql(&self) -> String {
        match self {
            Some(v) => v.to_sql(),
            None => "null".to_string(),
        }
    }
}

impl<T: ToSql> ToSql for Vec<T> {
    fn to_sql(&self) -> String {
        let all: Vec<String> = self.iter().map(|v| v.to_sql()).collect();
        format!("[{}]", all.join(", "))
    }
}

fn bind(params: &[&dyn ToSql]) {
    for (i, p) in params.iter().enumerate() {
        println!("{i}: {}", p.to_sql());
    }
}

fn main() {
    let name = Some("ada".to_string());
    let missing: Option<i64> = None;
    let many = vec![3i64, 4];
    let n = 7i64;
    bind(&[&n, &name, &missing, &many]);
}
