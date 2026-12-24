fn parse(text: &str) -> u64 {
    let mut total = 0;
    for line in text.lines() {
        if let Some((lo, hi)) = line.split_once('-')
            && let (Ok(start), Ok(end)) = (u64::from_str_radix(lo, 16), u64::from_str_radix(hi, 16))
        {
            total += end - start;
        }
    }
    total
}

struct Hold {
    armed: u32,
}

impl Hold {
    fn arm(&mut self, ranges: &[(u64, u64)]) -> Result<u32, String> {
        self.armed += ranges.len() as u32;
        if self.armed > 2 { Err(format!("full at {}", self.armed)) } else { Ok(self.armed) }
    }
}

fn create(hold: &mut Hold, n: u64) -> &'static str {
    if n > 0
        && let Err(e) = hold.arm(&[(n, n)])
    {
        println!("{e}");
        "failed"
    } else {
        "armed"
    }
}

fn last(words: &[&str], stop: bool) -> Option<u32> {
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        i += 1;
        if !word.is_empty()
            && let (Ok(a), Some(b)) = (word.parse::<u32>(), word.len().checked_sub(1))
            && a > 1
        {
            if stop {
                return Some(a + b as u32);
            }
            continue;
        }
        println!("skipped {word:?}");
    }
    None
}

fn main() {
    println!("{}", parse("10-20\nx-1\nff-100\nnone"));
    let mut h = Hold { armed: 0 };
    for n in [0, 1, 2, 3] {
        println!("{}", create(&mut h, n));
    }
    println!("{:?} {:?}", last(&["", "1", "22", "x"], true), last(&["33", "4"], false));
}
