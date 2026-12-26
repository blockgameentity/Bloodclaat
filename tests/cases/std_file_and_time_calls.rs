use std::os::unix::fs::{MetadataExt, PermissionsExt};

fn main() {
    let dirs = vec![std::path::PathBuf::from("/a"), std::path::PathBuf::from("/b c")];
    let joined = std::env::join_paths(&dirs).unwrap();
    println!("{}", joined.to_string_lossy());
    println!("{}", std::env::join_paths(["/x:y"]).is_err());
    println!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let file = std::env::temp_dir().join("std_file_and_time_calls_probe");
    std::fs::write(&file, "x").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    let md = std::fs::metadata(&file).unwrap();
    println!("{:o} {}", md.permissions().mode() & 0o777, md.uid() == std::fs::metadata("/proc/self").unwrap().uid());
    std::fs::remove_file(&file).unwrap();
    // Refused: there is no such file.
    let gone = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600));
    println!("{:?}", gone.map_err(|e| e.kind()));
}
