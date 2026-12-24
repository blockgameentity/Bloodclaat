fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("file_locks_probe");
    let first = std::fs::File::create(&path)?;
    let second = std::fs::File::open(&path)?;
    first.lock()?;
    println!("{} {}", second.try_lock().is_err(), second.try_lock_shared().is_ok());
    first.unlock()?;
    println!("{}", second.try_lock().is_ok());
    println!("{}", first.try_lock_shared().is_err());
    drop(second);
    first.lock_shared()?;
    std::fs::remove_file(&path)
}
