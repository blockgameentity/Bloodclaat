//! Setting the environment, links and truncation, and a `Duration` by default.
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

#[derive(Default)]
struct Totals {
    spent: Duration,
    count: u32,
}

pub fn run() -> String {
    let mut out = String::new();
    unsafe { std::env::set_var("BLOODCLAAT_CASE", "one=two") };
    out.push_str(&format!("{:?} ", std::env::var("BLOODCLAAT_CASE")));
    unsafe { std::env::remove_var("BLOODCLAAT_CASE") };
    out.push_str(&format!("{:?} ", std::env::var("BLOODCLAAT_CASE")));
    let dir = format!("{}/bloodclaat-env-{}", std::env::temp_dir().display(), std::process::id());
    std::fs::create_dir_all(&dir).unwrap();
    let real = format!("{dir}/real");
    let mut file = File::create(&real).unwrap();
    file.write_all(b"0123456789").unwrap();
    file.set_len(4).unwrap();
    drop(file);
    out.push_str(&format!("{} ", std::fs::read_to_string(&real).unwrap()));
    let link = format!("{dir}/link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let link = Path::new(&link);
    out.push_str(&format!("{} {} ", link.is_symlink(), Path::new(&real).is_symlink()));
    let target = std::fs::read_link(link).unwrap();
    out.push_str(&format!("{} ", target.display().to_string().ends_with("/real")));
    let real_of = std::fs::canonicalize(link).unwrap();
    let beside = link.parent().unwrap().canonicalize().unwrap();
    let expected = beside.join("real");
    out.push_str(&format!("{} ", real_of == expected));
    out.push_str(&format!("{:?} ", std::fs::read_link(&real).map_err(|e| e.kind())));
    out.push_str(&format!("{:?} ", std::fs::canonicalize("/nonexistent/x").map_err(|e| e.to_string())));
    std::fs::remove_dir_all(&dir).unwrap();
    let totals = Totals::default();
    out.push_str(&format!("{} {:?} {}", Path::new(&dir).exists(), totals.spent, totals.count));
    out
}
