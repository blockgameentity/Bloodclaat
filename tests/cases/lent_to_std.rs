use std::process::Command;

fn name(ok: bool) -> Result<String, std::io::Error> {
    if ok {
        Ok(String::from("true"))
    } else {
        Err(std::io::Error::other("no"))
    }
}

fn run() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("lent_to_std_{}", std::process::id()));
    std::fs::write(&path, name(true)?)?;
    std::fs::write(&path, format!("{}?", std::fs::read_to_string(&path)?))?;
    println!("{}", std::fs::read_to_string(&path)?);
    std::fs::remove_file(&path)?;
    let ran = Command::new(match std::env::current_exe() {
        Ok(_) => name(true)?,
        Err(_) => name(false)?,
    })
    .status()?;
    println!("{}", ran.success());
    Ok(())
}

fn main() {
    println!("{}", run().is_ok());
}
