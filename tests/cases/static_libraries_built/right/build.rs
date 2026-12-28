use std::process::Command;

fn run(command: &mut Command) {
    assert!(command.status().expect("a C compiler and ar").success());
}

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    run(Command::new("cc").args(["-O1", "-c", "mix.c", "-o"]).arg(format!("{out}/mix.o")));
    run(Command::new("ar").arg("crs").arg(format!("{out}/libright_core.a")).arg(format!("{out}/mix.o")));
    println!("cargo:rerun-if-changed=mix.c");
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=right_core");
    println!("cargo:rustc-link-lib=m");
}
