use std::time::Duration;

fn parsed(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse::<u32>()
}

fn main() {
    let results: Vec<Result<u32, std::num::ParseIntError>> = ["1", "x", "3"].iter().map(|s| parsed(s)).collect();
    let good: Vec<u32> = results.into_iter().filter_map(Result::ok).collect();
    println!("{good:?}");
    let pairs: [(Option<u32>, Option<u32>); 4] = [(None, None), (Some(1), None), (None, Some(0)), (Some(7), Some(3))];
    for (a, b) in pairs {
        println!("{:?} {:?} {:?}", a.max(b), a.min(b), Ord::max(a, b));
    }
    for s in [0.0, 0.25, 1.5] {
        let d = Duration::from_secs_f64(s);
        println!("{} {}", d.as_millis(), d.as_secs());
    }
    for text in ["1.5", "-0.25", "3", "x", "", "1e3", "inf"] {
        match text.parse::<f32>() {
            Ok(v) => println!("{v}"),
            Err(_) => println!("bad {text}"),
        }
    }
    let nums = [5u32, 2, 8, 3, 9];
    let (even, odd): (Vec<u32>, Vec<u32>) = nums.iter().copied().partition(|n| n % 2 == 0);
    println!("{even:?} {odd:?}");
    let dir = std::env::temp_dir().join(format!("bloodclaat_small_std_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), "hello").unwrap();
    let copied = std::fs::copy(dir.join("a.txt"), dir.join("b.txt")).unwrap();
    println!("{copied} {}", std::fs::read_to_string(dir.join("b.txt")).unwrap());
    println!("{}", std::fs::copy(dir.join("none"), dir.join("c.txt")).is_err());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path().file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    println!("{names:?} {}", std::path::Path::new("x/y.txt").to_string_lossy());
    std::fs::remove_dir_all(&dir).unwrap();
}
