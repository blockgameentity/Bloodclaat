struct Job {
    content: Option<String>,
    words: Vec<String>,
}

fn parse(t: &str) -> Vec<String> {
    t.split_whitespace().map(str::to_string).collect()
}

fn join(lines: &[String]) -> Option<String> {
    if lines.is_empty() {
        return None;
    }
    Some(lines.join("+"))
}

fn best(job: &Job) -> Option<String> {
    if let Some(t) = job.content.as_deref().filter(|t| !t.trim().is_empty()) {
        if let Some(json) = join(&parse(t)) {
            return Some(json);
        }
    }
    join(&job.words)
}

fn main() {
    for content in [Some("a b"), Some("  "), None] {
        let job = Job { content: content.map(str::to_string), words: vec!["w".to_string()] };
        println!("{:?}", best(&job));
    }
}
