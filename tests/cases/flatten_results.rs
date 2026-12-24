fn halves(of: u32) -> Result<u32, String> {
    if of % 2 == 0 { Ok(of / 2) } else { Err(format!("{of} is odd")) }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("flatten_results_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["b", "a"] {
        std::fs::write(dir.join(name), name).unwrap();
    }
    let mut names = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let again: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    println!("{names:?} {}", again.len());
    let listed = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str().map(str::to_string)).count();
    println!("{listed}");
    std::fs::remove_dir_all(&dir).unwrap();

    let made: Vec<u32> = (1..9).map(halves).into_iter().flatten().collect();
    let listed: Vec<Result<u32, String>> = vec![halves(4), halves(5)];
    let kept: Vec<u32> = listed.into_iter().flatten().collect();
    println!("{made:?} {kept:?}");
}
