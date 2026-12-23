//! Metadata, directory listings, the last OS error and `thread::panicking`.
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn fill(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir.join("sub"))?;
    let mut f = File::create(dir.join("a.txt"))?;
    f.write_all(b"12345")?;
    std::fs::write(dir.join("b"), "xy")?;
    Ok(())
}

fn describe(path: &Path) -> std::io::Result<()> {
    let m = std::fs::metadata(path)?;
    println!("{} {} {}", m.is_dir(), m.is_file(), if m.is_file() { m.len() } else { 0 });
    println!("{}", m.file_type().is_symlink());
    println!("{}", m.modified()? > std::time::SystemTime::UNIX_EPOCH);
    Ok(())
}

fn list(dir: &Path) -> std::io::Result<()> {
    let mut names: Vec<String> = Vec::new();
    let mut total = 0;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_file() {
            total += entry.metadata()?.len();
        }
        println!("{}", entry.path().starts_with(dir));
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for n in &names {
        println!("{}", n);
    }
    println!("{}", total);
    Ok(())
}

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("bloodclaat-meta-{}", std::process::id()));
    fill(&dir)?;
    describe(&dir)?;
    describe(&dir.join("a.txt"))?;
    list(&dir)?;
    if let Err(e) = describe(&dir.join("nothing")) {
        println!("{}", e);
    }
    if let Err(e) = list(&dir.join("b")) {
        println!("{}", e);
    }
    println!("{}", std::thread::panicking());
    let e = std::io::Error::last_os_error();
    println!("{}", e.raw_os_error().is_some());
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
