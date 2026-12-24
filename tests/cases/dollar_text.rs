// A dollar sign in text is a dollar sign, also before a `{` or a name in scope: Blood reads `${x}`
// and `$x` as interpolation, which would put a value in without a word.
use std::fmt::Write;

const HOME: &str = "${name}";

struct Shim(u32);

impl std::fmt::Display for Shim {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "${{this}} $this ${} $${{this}}", self.0)
    }
}

pub fn run() -> String {
    let name = "value";
    let x = 7;
    let mut out = format!("${{name}} ${} $${{x}} $name $ {{}} $$\n", name);
    out.push_str(&format!("${{XDG_RUNTIME_DIR:-/run/user/$(id -u)}} ${name} $\n"));
    writeln!(out, "${{name}} ${x} ${}{}", '{', x).unwrap();
    out.write_fmt(format_args!("$x ${{x}} {x}$\n")).unwrap();
    println!("${{name}} $name ${x}");
    out.push_str("${name} $name $$ plain\n");
    out.push_str(r#"${name} "$x" raw"#);
    out.push_str(HOME);
    out.push_str(&format!(" {HOME} {} {:?}", "${x}", "$name ${x}"));
    out.push('$');
    for byte in b"${x}$name" {
        write!(out, " {byte}").unwrap();
    }
    let matched = match name {
        "${name}" => "dollar",
        "value" => "value",
        _ => "other",
    };
    format!("{out}\n{matched} {} ${}", Shim(3), matched.len())
}
