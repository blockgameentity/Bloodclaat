// How each end of a program treats what standard output still holds, and where that comes against
// standard error. The program runs itself once for each, with both streams into one pipe.
use std::io::Write;
use std::process::{Command, ExitCode, abort, exit};
use std::thread;

fn told(how: &str) -> ExitCode {
    println!("a line");
    print!("held");
    eprintln!("an error");
    match how {
        "return" => ExitCode::SUCCESS,
        "code" => ExitCode::from(4),
        "exit" => exit(5),
        "abort" => abort(),
        "signal" => {
            let me = std::process::id().to_string();
            Command::new("kill").arg("-TERM").arg(me).status().unwrap();
            thread::sleep(std::time::Duration::from_secs(20));
            ExitCode::SUCCESS
        }
        "flush" => {
            std::io::stdout().flush().unwrap();
            eprintln!("after");
            abort()
        }
        "child" => {
            Command::new("echo").arg("the child").status().unwrap();
            ExitCode::SUCCESS
        }
        "threads" => {
            let all: Vec<_> = (0..8)
                .map(|t| thread::spawn(move || for i in 0..200 { println!("thread {t} line {i}") }))
                .collect();
            for t in all {
                t.join().unwrap();
            }
            ExitCode::SUCCESS
        }
        _ => {
            let none: Option<u32> = how.strip_prefix("no such").map(|_| 1);
            println!("{}", none.unwrap());
            ExitCode::SUCCESS
        }
    }
}

fn main() -> ExitCode {
    if let Some(how) = std::env::args().nth(1) {
        return told(&how);
    }
    let me = std::env::args().next().unwrap();
    for how in ["return", "code", "exit", "abort", "signal", "flush", "child", "threads", "panic"] {
        let got = Command::new("sh").arg("-c").arg("exec \"$0\" \"$1\" 2>&1").arg(&me).arg(how).output().unwrap();
        let text = String::from_utf8(got.stdout).unwrap();
        println!("{how}: {:?}, success {}", got.status.code(), got.status.success());
        if how == "panic" {
            // The message differs; what was held comes after it.
            println!("{} {}", text.starts_with("a line\nan error\n"), text.ends_with("held"));
        } else if how == "threads" {
            // What was held goes out before the first whole line of a thread, whichever that is.
            let text = text.replace("held", "");
            let mut lines: Vec<&str> = text.lines().collect();
            lines.sort();
            println!("{} lines: {} .. {}", lines.len(), lines[0], lines[lines.len() - 1]);
            println!("whole: {}", lines.iter().filter(|l| l.starts_with("thread ")).count());
        } else {
            println!("{text:?}");
        }
    }
    ExitCode::SUCCESS
}
