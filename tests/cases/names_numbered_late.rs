// Names with a number of the author's own, declared after what the translation has to name itself. All of one type: two that went by
// one name would give another number, and no refusal.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {}", self.id);
    }
}

fn loud(id: u32) -> Loud {
    Loud { id }
}

fn say(x: u32) -> Option<u32> {
    println!("say {x}");
    if x > 100 { None } else { Some(x) }
}

// What is asked first is kept beside a value that ends, each of them named.
fn tried(x: u32) -> Option<u32> {
    let n = say(x)? * 10 + loud(x + 1).id;
    println!("mid {n}");
    let held_2 = say(x + 2)? * 100 + loud(x + 3).id;
    let held_3 = held_2 * 2 + loud(held_2).id;
    Some(held_3 * 3 + say(x + 4)? * 7 + loud(x + 5).id + held_2)
}

fn late(all: &[u32]) -> u32 {
    let first = all.iter().map(|n| n * 2).find(|n| *n > 4).unwrap_or(1);
    let second = all.iter().position(|n| *n == 5).map(|n| n as u32).unwrap_or(first);
    let (a, b) = (all.iter().copied().max().unwrap_or(0), say(first).unwrap_or(second));
    println!("{first} {second} {a} {b}");
    let made_3 = first * 1000 + second;
    let made_2 = made_3 + say(a).map(|n| n + b).unwrap_or(made_3);
    let items_1 = all.iter().map(|n| n + made_2).sum::<u32>();
    let found_4 = all.iter().rev().find(|n| **n < 5).copied().unwrap_or(items_1);
    let held_2 = loud(found_4).id + say(items_1 % 90).unwrap_or(made_2);
    let result_2 = { let end = loud(held_2); end.id + made_3 };
    println!("{made_3} {made_2} {items_1} {found_4} {held_2} {result_2}");
    made_3 + made_2 * 2 + items_1 * 3 + found_4 * 5 + held_2 * 7 + result_2 * 11
}

// In a closure, and in one within it.
fn within(all: &[u32]) -> Vec<u32> {
    let base = say(3).unwrap_or(1) + loud(4).id;
    all.iter()
        .map(|n| {
            let first = say(*n).unwrap_or(base) + loud(n + base).id;
            let held_2 = all.iter().map(|m| {
                let made_1 = m * first;
                made_1 + say(*m).unwrap_or(made_1)
            }).sum::<u32>();
            let made_2 = held_2 + loud(first).id;
            made_2 * 3 + held_2
        })
        .collect()
}

pub fn run() -> String {
    let all = [1, 2, 3, 5, 8];
    format!("{:?} {:?} {:?} {} {:?}", tried(1), tried(98), tried(200), late(&all), within(&all[..2]))
}
