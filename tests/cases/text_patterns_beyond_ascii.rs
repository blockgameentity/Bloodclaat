//! Text patterns holding letters of more than one byte, alone and in alternatives.

fn teaches(role: &str) -> bool {
    matches!(role, "Lærer" | "Laerer" | "Pædagog" | "Vikar")
}

fn kind(role: &str) -> u32 {
    match role {
        "elev" => 1,
        "Lærer" | "Ærø" => 2,
        "Pædagog" => 3,
        "æ \"ø\"\n" => 4,
        _ => 0,
    }
}

pub fn run() -> String {
    let all = ["Lærer", "Laerer", "Ærø", "Pædagog", "æ \"ø\"\n", "Vikar", "elev", "å"];
    let seen: Vec<(bool, u32)> = all.iter().map(|r| (teaches(r), kind(r))).collect();
    format!("{seen:?}")
}
