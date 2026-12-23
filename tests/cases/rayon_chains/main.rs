//! The order and the answers of rayon's chains, and what its pools say.

use rayon::prelude::*;

struct Draw {
    name: String,
    size: u64,
}

struct Held {
    pool: rayon::ThreadPool,
}

fn checked(n: u64) -> Result<(), String> {
    if n % 30 == 29 { Err(format!("bad {n}")) } else { Ok(()) }
}

fn spin(n: u64) -> u64 {
    let mut x = n;
    for i in 0..200u64 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(i);
    }
    x % 1000
}

fn inside() -> (bool, usize) {
    (rayon::current_thread_index().is_some(), rayon::current_num_threads().min(3))
}

pub fn run() -> String {
    let mut out = String::new();
    let draws: Vec<Draw> = (0..500u64).map(|i| Draw { name: format!("d{i}"), size: i * 7 % 101 }).collect();

    let names: Vec<String> = draws.par_iter().map(|d| format!("{}:{}", d.name, d.size)).collect();
    out += &format!("{} {} {}\n", names.len(), names[0], names[499]);
    let big: Vec<u64> = draws.par_iter().filter(|d| d.size > 90).map(|d| d.size).collect();
    out += &format!("{big:?}\n");
    let halves: Vec<u64> = draws.par_iter().filter_map(|d| if d.size % 2 == 0 { Some(d.size / 2) } else { None }).collect();
    out += &format!("{} {:?}\n", halves.len(), &halves[..5]);
    let letters: Vec<String> = draws.par_iter().with_min_len(32).flat_map_iter(|d| d.name.chars().skip(1).map(|c| c.to_string())).collect();
    out += &format!("{} {}\n", letters.len(), letters.iter().take(20).cloned().collect::<String>());
    let numbered: Vec<(usize, u64)> = draws.par_iter().map(|d| d.size).enumerate().collect();
    out += &format!("{:?}\n", &numbered[numbered.len() - 3..]);
    let extra: Vec<u64> = (0..500).map(spin).collect();
    let sums: Vec<u64> = draws.par_iter().zip(extra.par_iter()).map(|(d, e)| d.size * 10000 + e).collect();
    out += &format!("{} {}\n", sums[1], sums[498]);
    let both: Vec<u64> = draws.par_iter().flat_map_iter(|d| [d.size]).chain(extra.par_iter().filter(|&&e| e < 50).map(|&e| e)).collect();
    out += &format!("{} {:?}\n", both.len(), &both[497..505]);
    let owned: Vec<String> = names.clone().into_par_iter().map(|n| n + "!").collect();
    out += &format!("{}\n", owned[77]);

    let total: u64 = (0..10000u64).into_par_iter().map(spin).sum();
    let joined = draws.par_iter().map(|d| d.name.clone()).reduce(String::new, |a, b| a + &b);
    let product = (1..20u64).into_par_iter().reduce(|| 1, |a, b| a * b % 1_000_000_007);
    out += &format!("{total} {} {} {product}\n", joined.len(), &joined[..30]);
    out += &format!("{:?} {}\n", extra.par_iter().max(), draws.par_iter().filter(|d| d.size == 3).count());

    let fine = (0..29u64).into_par_iter().try_for_each(checked);
    let failed = (0..1000u64).into_par_iter().try_for_each(checked);
    out += &format!("{fine:?} {failed:?}\n");
    let tried: Result<Vec<u64>, String> = (0..100u64).into_par_iter().map(|n| checked(n).map(|_| n)).collect();
    out += &format!("{tried:?}\n");

    let table: Vec<Vec<u64>> = (0..40u64).into_par_iter().map(|row| (0..40u64).into_par_iter().map(|col| spin(row * col)).collect()).collect();
    out += &format!("{}\n", table.iter().map(|r| r.iter().sum::<u64>()).sum::<u64>());

    let mut slots: Vec<u64> = (0..20).collect();
    let mut tasks: Vec<String> = (0..20).map(|i| format!("t{i}")).collect();
    slots.par_iter_mut().for_each(|s| *s += 100);
    let mut grid = vec![0u64; 5000];
    grid.par_iter_mut().enumerate().for_each(|(i, g)| {
        if i % 7 != 0 {
            *g = spin(i as u64) + extra[i % 500];
        }
    });
    slots.par_iter_mut().for_each(|s| *s *= 3);
    out += &format!("{} {:?}\n", grid.iter().sum::<u64>(), &grid[4990..]);
    let written: Vec<usize> = slots
        .par_iter_mut()
        .zip(tasks.par_iter_mut())
        .enumerate()
        .map(|(i, (slot, task))| {
            *slot += i as u64;
            task.push('.');
            task.len()
        })
        .collect();
    out += &format!("{slots:?} {} {}\n", tasks[19], written.iter().sum::<usize>());

    let pool = rayon::ThreadPoolBuilder::new().num_threads(3).thread_name(|i| format!("w{i}")).build().inspect_err(|e| println!("no pool: {e:?}")).unwrap();
    let held = Held { pool };
    out += &format!("outside {}\n", rayon::current_thread_index().is_some());
    let got = held.pool.install(|| {
        let seen: Vec<(bool, usize)> = (0..64u64).into_par_iter().map(|_| inside()).collect();
        (inside(), seen.iter().all(|s| s.0 && s.1 == 3))
    });
    out += &format!("installed {got:?}\n");
    out += &format!("outside {}\n", rayon::current_thread_index().is_some());
    out
}
